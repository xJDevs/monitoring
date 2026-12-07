//! The macOS processes that confuse the most, explained in one line each. None of them is closed
//! from here: macOS needs them, or brings them back on its own.

/// A process name, what it is, and what happens if it is closed.
pub struct KnownProcess {
    pub name: &'static str,
    pub what_it_is: &'static str,
    pub if_closed: &'static str,
}

const fn known(
    name: &'static str,
    what_it_is: &'static str,
    if_closed: &'static str,
) -> KnownProcess {
    KnownProcess {
        name,
        what_it_is,
        if_closed,
    }
}

#[rustfmt::skip]
pub const KNOWN_PROCESSES: &[KnownProcess] = &[
    known("WindowServer", "Dibuja todo lo que ves: ventanas, menús y el cursor.", "Si lo cierras se cierra tu sesión y pierdes lo no guardado."),
    known("kernel_task", "El corazón de macOS. Si la Mac se calienta, ocupa CPU a propósito para enfriarla.", "No se puede cerrar."),
    known("launchd", "El primer proceso: arranca y vigila a todos los demás.", "No se puede cerrar."),
    known("loginwindow", "Tu sesión de usuario.", "Si lo cierras se cierra tu sesión."),
    known("mds_stores", "Spotlight indexando tus archivos. Baja solo cuando termina.", "No lo cierres: vuelve a empezar desde cero."),
    known("mds", "Spotlight: coordina la búsqueda de archivos.", "No lo cierres: macOS lo vuelve a abrir."),
    known("mdworker", "Spotlight leyendo archivos nuevos o cambiados.", "Termina solo en unos minutos."),
    known("mdworker_shared", "Spotlight leyendo archivos nuevos o cambiados.", "Termina solo en unos minutos."),
    known("corespotlightd", "Spotlight indexando lo que hay dentro de las apps.", "Termina solo."),
    known("Spotlight", "La búsqueda de Spotlight (Cmd+Espacio).", "Se vuelve a abrir sola."),
    known("photoanalysisd", "Fotos analizando caras y objetos de tu biblioteca cuando la Mac está quieta.", "Vuelve más tarde; mejor déjalo terminar."),
    known("mediaanalysisd", "Analiza el texto y los objetos de tus fotos y videos.", "Vuelve más tarde; mejor déjalo terminar."),
    known("bird", "Sincroniza tu iCloud Drive.", "iCloud deja de sincronizar hasta que vuelve solo."),
    known("cloudd", "Habla con iCloud por tus apps: fotos, notas, contraseñas.", "iCloud se corta hasta que vuelve solo."),
    known("nsurlsessiond", "Descargas en segundo plano de las apps y de macOS.", "Las descargas se cortan y empiezan de nuevo."),
    known("coreaudiod", "El sonido de la Mac.", "El audio se corta unos segundos y vuelve."),
    known("syspolicyd", "Revisa que las apps que abres sean seguras (Gatekeeper).", "macOS lo necesita para abrir apps."),
    known("trustd", "Verifica los certificados de las conexiones seguras.", "macOS lo necesita; vuelve solo."),
    known("backupd", "Time Machine haciendo una copia de seguridad.", "La copia queda a medias; mejor páusala en Time Machine."),
    known("softwareupdated", "Busca y descarga actualizaciones de macOS.", "Vuelve solo; para pararlo, pausa la actualización en Ajustes."),
    known("Finder", "El escritorio y las ventanas de archivos.", "macOS lo vuelve a abrir al instante."),
    known("Dock", "El Dock y el cambio entre apps.", "Se reinicia solo; no ganas nada."),
    known("SystemUIServer", "Los íconos de la barra de menús.", "Se vuelve a abrir solo."),
    known("ControlCenter", "El Centro de control.", "Se vuelve a abrir solo."),
    known("WindowManager", "Stage Manager y el orden de las ventanas.", "Se vuelve a abrir solo."),
    known("cfprefsd", "Guarda los ajustes de cada app.", "Las apps pueden perder un ajuste recién cambiado."),
    known("fseventsd", "Avisa a las apps cuando cambian tus archivos.", "macOS lo necesita; vuelve solo."),
    known("hidd", "Teclado, mouse y trackpad.", "Dejan de responder un momento."),
    known("bluetoothd", "El Bluetooth.", "Tus audífonos y teclados se desconectan un momento."),
    known("sharingd", "AirDrop, Handoff y compartir entre tus equipos.", "AirDrop deja de andar hasta que vuelve solo."),
    known("powerd", "La energía: cuándo dormir la Mac y la batería.", "macOS lo necesita; vuelve solo."),
];

pub fn find_known_process(name: &str) -> Option<&'static KnownProcess> {
    KNOWN_PROCESSES.iter().find(|known| known.name == name)
}
