#!/usr/bin/env bash
#
# Cada cosa con su paso, y todo al día. Corre sobre la carpeta del proyecto:
#
#   bash scripts/revisar-pasos.sh          (o con la carpeta: bash scripts/revisar-pasos.sh <carpeta>)
#
# Con git, `.githooks/pre-commit` lo corre antes de cada commit; sin git, se corre al cerrar cada fase
# del plan. Sale en 0 si todo está en orden. Si no, lista lo que falta y sale en 1.
#
# 1. Cada fila de la tabla de herramientas (la de especificacion.md en el nivel 1; KB_PICKS de
#    docs/engineering-decisions.md en los niveles 2 y 3) dice quién la llama, y cada uno que nombra
#    la nombra de vuelta (por el nombre de la primera columna, sin lo que va entre paréntesis, como
#    palabra entera: «Arc» no cuenta dentro de «search»):
#    - una skill (`nombre`): su carpeta en .agents/skills/ la nombra, o un script o una plantilla que
#      la skill usa (`scripts/importar.py`, `plantillas/mes.md`); si la skill todavía no existe,
#      una casilla del plan nombra la skill y la cosa (es la casilla que la escribe);
#    - una fase («Fase 3», «fase Pulir»): esa sección de plan.md la nombra;
#    - un ticket (ABC-12): su fila en docs/MVP.md (la que empieza con su id) la nombra;
#    - AGENTS.md, para lo que vale en todos los pasos: AGENTS.md la nombra.
#    Una galería (su grupo o su necesidad lo dice) no se revisa: es para el dueño, no la llama ningún paso.
# 2. Cada skill de .agents/skills/ la nombra AGENTS.md u otra skill. El plan no alcanza: se termina, y
#    AGENTS.md es lo que el agente lee siempre.
# 3. Cada casilla marcada del plan que nombra la ruta de un archivo o una carpeta (`scripts/importar.py`,
#    `docs/design.md`, `src/assets/fonts/`) apunta a una que existe. Si se borró o cambió de nombre, la
#    casilla se pone al día. No se revisan: un nombre sin carpeta (`chequeo.json` puede salir de cada
#    corrida), lo que git ignora ni la casilla que dice que algo se borró, se movió o se reemplazó.
# 4. Con git: AGENTS.md, README.md y las skills no nombran un archivo o una skill que la historia borró
#    y que hoy no existe.
#
# Lo demás de la revisión (los pasos de una orquestadora, las reglas de cada paso, el material) lo
# mira el agente. Compatible con el bash 3.2 de macOS. Pruebas: revisar-pasos.test.sh, al lado.

set -uo pipefail

dir=${1:-.}
cd "$dir" || exit 2

if [ -f docs/engineering-decisions.md ]; then
  table_file=docs/engineering-decisions.md
  plan_file=docs/MVP.md
elif [ -f especificacion.md ]; then
  table_file=especificacion.md
  plan_file=plan.md
else
  table_file=''
  plan_file=plan.md
fi

problems=0
rows=0
skills=0
miss() { printf '  ✗ %s\n' "$1"; problems=$((problems + 1)); }

# Las filas de la tabla, una por línea: nombre <TAB> grupo <TAB> quién lo llama.
# La primera línea es HEADER si la tabla tiene la columna de quién lo llama.
table_rows() {
  awk '
    function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
    function clean(s,   t) {
      gsub(/\*\*/, "", s); gsub(/`/, "", s)
      while (match(s, /\[[^]]*\]\([^)]*\)/)) {
        t = substr(s, RSTART + 1, RLENGTH); t = substr(t, 1, index(t, "]") - 1)
        s = substr(s, 1, RSTART - 1) t substr(s, RSTART + RLENGTH)
      }
      sub(/ +\(.*$/, "", s)
      return trim(s)
    }
    BEGIN { FS = "|" }
    !open && /^\|/ && (/Quién lo llama/ || /Called by/) {
      for (i = 2; i < NF; i++) {
        h = trim($i)
        if (h == "Qué" || h == "Picked") n = i
        else if (h == "Grupo" || h == "Need") g = i
        else if (h ~ /^Quién lo llama/ || h ~ /^Called by/) c = i
      }
      open = 1; print "HEADER"; next
    }
    open && /^\|[ \t]*:?-/ { next }
    open && /^\|/ { printf "%s\t%s\t%s\n", clean($n), (g ? trim($g) : ""), trim($c); next }
    open { exit }
  ' "$table_file"
}

# Cada casilla del plan en una sola línea: una casilla larga sigue en las líneas con sangría, también
# sus viñetas y los párrafos con sangría después de una línea en blanco.
casillas() {
  [ -f "$plan_file" ] || return 0
  awk '
    /^[ \t]*- \[[ xX]\]/ { if (cur != "") print cur; cur = $0; next }
    /^[ \t]*$/ { next }
    cur != "" && /^[ \t]+[^ \t]/ { cur = cur " " $0; next }
    { if (cur != "") print cur; cur = "" }
    END { if (cur != "") print cur }
  ' "$plan_file"
}

# El texto de la sección de plan.md cuyo título es «Fase <t>» (número) o contiene <t> (palabra).
fase() {
  [ -f "$plan_file" ] || return 0
  awk -v t="$1" '
    /^## / {
      h = tolower($0); inside = 0
      if (t ~ /^[0-9]+$/) { if (h ~ ("fase " t "([^0-9]|$)")) inside = 1 }
      else if (index(h, tolower(t))) inside = 1
      next
    }
    inside { print }
  ' "$plan_file"
}

escape_re() { printf '%s' "$1" | sed -e 's/[][\.*^$+?(){}|]/\\&/g'; }

# El nombre como palabra entera, sin distinguir mayúsculas (para grep -E): «Arc» no es parte de
# «search», y un espacio del nombre acepta el salto de línea de una casilla larga.
word_re() {
  local escaped
  escaped=$(escape_re "$1" | sed -e 's/[[:space:]][[:space:]]*/[[:space:]]+/g')
  printf '(^|[^[:alnum:]_])%s([^[:alnum:]_]|$)' "$escaped"
}

# La fila de la tabla de docs/MVP.md donde una celda empieza con el id del ticket: «| ABC-3 | …» o
# «| 3 | ABC-3 — …». La fila de otro ticket que solo lo menciona no cuenta.
ticket_row() {
  [ -f "$plan_file" ] || return 0
  awk -v t="$1" '
    BEGIN { FS = "|" }
    /^\|/ {
      for (i = 2; i < NF; i++) {
        c = $i; gsub(/[*`[]/, "", c); sub(/^[ \t]+/, "", c)
        if (index(c, t) == 1 && substr(c, length(t) + 1, 1) !~ /[0-9]/) { print; next }
      }
    }
  ' "$plan_file"
}

# skill_names <regex> <skill> -> la skill lo nombra: su carpeta, o un script o una plantilla que usa.
# Los documentos del proyecto (AGENTS.md, el plan, la especificación) no cuentan como plantilla.
skill_names() {
  grep -rqiE -- "$1" ".agents/skills/$2" && return 0
  local file
  while IFS= read -r file; do
    case ${file##*/} in
      AGENTS.md | CLAUDE.md | README.md | SKILL.md | plan.md | especificacion.md | MVP.md | engineering-decisions.md) continue ;;
    esac
    [ -f "$file" ] && grep -qiE -- "$1" "$file" && return 0
  done < <(grep -rohE '[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*\.(py|mjs|cjs|js|ts|sh|swift|md|html)' ".agents/skills/$2" | sort -u)
  return 1
}

called_by() { # called_by <nombre> <quién lo llama> -> cada skill, fase, ticket o AGENTS.md que nombra lo nombra de vuelta
  local name=$1 caller=$2 named=0 why='' token row re
  re=$(word_re "$name")
  while IFS= read -r token; do
    case $token in '' | */* | *.* | *' '*) continue ;; esac
    named=1
    if [ -d ".agents/skills/$token" ]; then
      skill_names "$re" "$token" || why="$why la skill \`$token\` no lo nombra;"
    else
      casillas | grep -F -- "\`$token\`" | grep -qiE -- "$re" ||
        why="$why la skill \`$token\` no existe y ninguna casilla del plan la escribe nombrándolo;"
    fi
  done < <(printf '%s' "$caller" | grep -oE '`[^`]+`' | tr -d '`')
  for token in $(printf '%s' "$caller" | grep -oiE 'fase +[[:alnum:]]+' | awk '{ print $2 }'); do
    named=1
    fase "$token" | grep -qiE -- "$re" || why="$why la fase «${token}» del plan no lo nombra;"
  done
  for token in $(printf '%s' "$caller" | grep -oE '[A-Z][A-Z0-9]*-[0-9]+'); do
    named=1
    row=$(ticket_row "$token")
    if [ -z "$row" ]; then
      why="$why el ticket $token no tiene fila en $plan_file;"
    else
      printf '%s\n' "$row" | grep -qiE -- "$re" || why="$why la fila del ticket $token no lo nombra;"
    fi
  done
  case $caller in
    *AGENTS.md*)
      named=1
      { [ -f AGENTS.md ] && grep -qiE -- "$re" AGENTS.md; } || why="$why AGENTS.md no lo nombra;"
      ;;
  esac
  if [ "$named" -eq 0 ]; then
    miss "«${name}»: «${caller}» no nombra una skill (\`nombre\`), una fase (Fase N), un ticket (ABC-1) ni AGENTS.md"
  elif [ -n "$why" ]; then
    miss "«${name}»:${why%;}"
  fi
}

# --- 1. La tabla de herramientas ---------------------------------------------------------------------

if [ -n "$table_file" ]; then
  header=no
  while IFS=$'\t' read -r name group caller; do
    if [ "$name" = HEADER ]; then header=yes; continue; fi
    [ -n "$name" ] || continue
    case $group in *[Gg]aler* | *[Gg]aller*) continue ;; esac
    rows=$((rows + 1))
    case $caller in
      '' | *'{{'*) miss "«${name}»: no dice quién lo llama ni cuándo" ;;
      *) called_by "$name" "$caller" ;;
    esac
  done < <(table_rows)
  [ "$header" = yes ] ||
    miss "$table_file: la tabla de herramientas no tiene la columna «Quién lo llama y cuándo» («Called by, and when» en KB_PICKS)"
fi

# --- 2. Cada skill, con quién la llame ---------------------------------------------------------------

if [ -d .agents/skills ]; then
  for skill_dir in .agents/skills/*/; do
    [ -d "$skill_dir" ] || continue # sin skills todavía: el glob queda sin expandir
    skill=$(basename "$skill_dir")
    skills=$((skills + 1))
    if { [ -f AGENTS.md ] && grep -qF -e "\`$skill\`" -e "skills/$skill/" AGENTS.md; } ||
      grep -rqF --exclude-dir="$skill" -e "\`$skill\`" -e "skills/$skill/" .agents/skills; then
      continue
    fi
    miss "la skill \`$skill\`: nadie la llama. Dale su fila en AGENTS.md (cuándo se usa), o que la nombre la skill del paso que la usa"
  done
fi

# --- 3. Las casillas marcadas apuntan a lo que existe ------------------------------------------------

is_git=no
git rev-parse --is-inside-work-tree >/dev/null 2>&1 && is_git=yes
PRUNE=(-not -path './node_modules/*' -not -path './.git/*')

# La ruta de un archivo (con su extensión) o de una carpeta (con la barra al final): no un comando, una
# rama (feat/x), un repo (dueño/repo), un paquete (@scope/x), un dominio, un hueco ni un nombre suelto.
looks_like_path() {
  case $1 in
    */*) ;;
    *) return 1 ;;
  esac
  case $1 in
    *[[:space:]]* | *'<'* | *'>'* | *'{'* | *'}'* | *'*'* | *'…'* | *'...'* | *'$'* | *'://'* | *'='* | *'#'* | *'?'* | *'|'* | \
      '~'* | '/'* | '-'* | '@'* | '!'*) return 1 ;;
  esac
  printf '%s' "${1%%/*}" | grep -qE '^[A-Za-z0-9-]+\.[A-Za-z]{2,}$' && return 1 # un dominio
  case $1 in */) return 0 ;; esac
  printf '%s' "${1##*/}" | grep -qiE '^.+\.(md|mdx|ts|tsx|js|jsx|mjs|cjs|json|jsonc|sh|py|css|scss|html|yml|yaml|toml|swift|sql|svg|png|jpe?g|webp|gif|mp3|mp4|wav|txt|csv|conf)$'
}

# La ruta existe tal cual, o algún archivo del proyecto termina en ella (`features/x/`, dicho desde src/).
path_exists() {
  local p=${1%/}
  [ -e "$p" ] && return 0
  [ -n "$(find . -path "*/$p" "${PRUNE[@]}" -print 2>/dev/null | head -n 1)" ]
}

ignored() { [ "$is_git" = yes ] && git check-ignore -q -- "${1%/}" 2>/dev/null; }

DELETION='borr|elimin|quit|sac[aoó]|muev|mov[ií]|renombr|reemplaz|remov|delet|renam|replac|drop|ya no'
while IFS= read -r box; do
  printf '%s' "$box" | grep -qiE -- "$DELETION" && continue
  while IFS= read -r token; do
    [ -n "$token" ] || continue
    looks_like_path "$token" || continue
    path_exists "$token" && continue
    ignored "$token" && continue
    short=$(printf '%s' "$box" | sed -e 's/^[[:space:]]*- \[[xX]\][[:space:]]*//' | cut -c 1-70)
    miss "$plan_file: la casilla marcada «${short}…» nombra \`$token\`, que no existe. Si se borró o cambió de nombre, pon al día la casilla; si nunca se hizo, desmárcala"
  done < <(printf '%s' "$box" | grep -oE '`[^`]+`' | tr -d '`' | sort -u)
done < <(casillas | grep -E '^[[:space:]]*- \[[xX]\]')

# --- 4. Con git: nada nombra lo que se borró ---------------------------------------------------------

if [ "$is_git" = yes ] && git rev-parse --verify --quiet HEAD >/dev/null; then
  docs=()
  for file in AGENTS.md README.md; do [ -f "$file" ] && docs+=("$file"); done
  if [ -d .agents/skills ]; then
    while IFS= read -r file; do docs+=("$file"); done < <(find -L .agents/skills -name '*.md' -type f | sort)
  fi
  gone=$(mktemp)
  trap 'rm -f "$gone"' EXIT
  git log --no-renames --diff-filter=D --name-only --relative --pretty=format: 2>/dev/null |
    sort -u | while IFS= read -r path; do
      case $path in */* | *.*) ;; *) continue ;; esac # «TODO» o «notas» sueltos son palabras, no rutas
      [ ! -e "$path" ] && printf '%s\n' "$path"
    done >"$gone"
  if [ -s "$gone" ] && [ "${#docs[@]}" -gt 0 ]; then
    # Los archivos borrados que algún documento nombra, como ruta entera (no dentro de otra).
    while IFS= read -r path; do
      re="(^|[^[:alnum:]_./-])$(escape_re "$path")([^[:alnum:]_/.-]|[.]([^[:alnum:]_]|$)|$)"
      for file in $(grep -lE -- "$re" "${docs[@]}" 2>/dev/null); do
        miss "$file nombra \`$path\`, que se borró. Ponlo al día: el nombre nuevo, o sácalo si ya no existe"
      done
    done < <(grep -ohFf "$gone" "${docs[@]}" 2>/dev/null | sort -u)
    # Las skills borradas (su carpeta ya no está) que AGENTS.md u otra skill siguen nombrando.
    while IFS= read -r skill; do
      [ -d ".agents/skills/$skill" ] && continue
      for file in $(grep -lF -e "\`$skill\`" -e "skills/$skill/" "${docs[@]}" 2>/dev/null); do
        miss "$file nombra la skill \`$skill\`, que se borró. Ponlo al día: la skill que la reemplaza, o sácala"
      done
    done < <(sed -n 's|^\.agents/skills/\([^/]*\)/.*|\1|p' "$gone" | sort -u)
  fi
fi

if [ "$problems" -eq 0 ]; then
  echo "✓ Cada cosa con su paso: $rows de la tabla y $skills skills, todas con quién las llama; nada nombra lo que ya no existe."
  exit 0
fi
echo "Cada cosa con su paso: $problems por poner al día. Lo decidido no se saca: a cada cosa, su paso; lo que cambió, al día en todo lo que lo nombra." >&2
exit 1
