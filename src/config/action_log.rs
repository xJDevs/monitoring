//! `~/.config/monitoring/acciones.log`: every close an agent asks for, one line each (spec E):
//! when, which agent, which app and what happened. The window shows the last one at its foot.

use std::{
    fs::{self, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
};

use super::config_file::config_folder;
use crate::system::clock::local_time_text;

const LOG_NAME: &str = "acciones.log";
/// The last line is always within the end of the file: lines are short.
const TAIL_BYTES: u64 = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionOutcome {
    Closed,
    Forced,
    Refused,
}

impl ActionOutcome {
    fn key(self) -> &'static str {
        match self {
            Self::Closed => "cerró",
            Self::Forced => "forzó",
            Self::Refused => "no cerró",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        [Self::Closed, Self::Forced, Self::Refused]
            .into_iter()
            .find(|outcome| outcome.key() == key)
    }

    /// «Claude cerró Slack», «Claude forzó el cierre de Slack», «Claude intentó cerrar Finder».
    fn verb(self) -> &'static str {
        match self {
            Self::Closed => "cerró",
            Self::Forced => "forzó el cierre de",
            Self::Refused => "intentó cerrar",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentAction {
    pub at_unix_seconds: u64,
    pub agent: String,
    pub app: String,
    pub outcome: ActionOutcome,
}

impl AgentAction {
    /// The line at the foot of the window: «Claude cerró Slack hace 2 min».
    pub fn describe(&self, now_unix_seconds: u64) -> String {
        let seconds = now_unix_seconds.saturating_sub(self.at_unix_seconds);
        let when = match seconds {
            0..60 => "recién".to_string(),
            60..3600 => format!("hace {} min", seconds / 60),
            3600..86_400 => format!("hace {} h", seconds / 3600),
            _ => format!("hace {} días", seconds / 86_400),
        };
        format!("{} {} {} {when}", self.agent, self.outcome.verb(), self.app)
    }

    /// `epoch · local time · agent · app · outcome · message`, separated by tabs.
    fn to_line(&self, message: &str) -> String {
        let fields = [
            self.at_unix_seconds.to_string(),
            local_time_text(self.at_unix_seconds),
            self.agent.clone(),
            self.app.clone(),
            self.outcome.key().to_string(),
            message.to_string(),
        ];
        let fields: Vec<String> = fields.iter().map(|field| one_field(field)).collect();
        fields.join("\t")
    }

    fn from_line(line: &str) -> Option<Self> {
        let mut fields = line.split('\t');
        let at_unix_seconds = fields.next()?.parse().ok()?;
        let _local_time = fields.next()?;
        Some(Self {
            at_unix_seconds,
            agent: fields.next()?.to_string(),
            app: fields.next()?.to_string(),
            outcome: ActionOutcome::from_key(fields.next()?)?,
        })
    }
}

/// A name or a message never breaks the line apart.
fn one_field(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ")
}

pub fn append(action: &AgentAction, message: &str) -> std::io::Result<()> {
    let folder = config_folder().ok_or_else(|| std::io::Error::other("no hay HOME"))?;
    fs::create_dir_all(&folder)?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join(LOG_NAME))?;
    writeln!(file, "{}", action.to_line(message))
}

/// The last action in the log, if there is one.
pub fn last_action() -> Option<AgentAction> {
    let mut file = fs::File::open(config_folder()?.join(LOG_NAME)).ok()?;
    let length = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(TAIL_BYTES)))
        .ok()?;
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).ok()?;
    String::from_utf8_lossy(&tail)
        .lines()
        .rev()
        .find_map(AgentAction::from_line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slack_closed() -> AgentAction {
        AgentAction {
            at_unix_seconds: 1_000_000,
            agent: "Claude".to_string(),
            app: "Slack".to_string(),
            outcome: ActionOutcome::Closed,
        }
    }

    #[test]
    fn a_line_reads_back_as_the_same_action() {
        let line = slack_closed().to_line("Le pedí a Slack que se cierre.");
        assert_eq!(AgentAction::from_line(&line), Some(slack_closed()));
    }

    #[test]
    fn a_tab_in_a_name_does_not_break_the_line() {
        let action = AgentAction {
            app: "Sla\tck".to_string(),
            ..slack_closed()
        };
        let read = AgentAction::from_line(&action.to_line("ok\nmás"));
        assert_eq!(read.map(|action| action.app), Some("Sla ck".to_string()));
    }

    #[test]
    fn the_foot_of_the_window_says_how_long_ago() {
        let action = slack_closed();
        assert_eq!(action.describe(1_000_030), "Claude cerró Slack recién");
        assert_eq!(action.describe(1_000_120), "Claude cerró Slack hace 2 min");
        let refused = AgentAction {
            app: "Finder".to_string(),
            outcome: ActionOutcome::Refused,
            ..slack_closed()
        };
        assert_eq!(
            refused.describe(1_007_200),
            "Claude intentó cerrar Finder hace 2 h"
        );
    }
}
