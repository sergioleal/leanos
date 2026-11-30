//! ulib::registry: a lista central dos aplicativos que aparecem no menu (`home`).
//!
//! Para um app novo aparecer no menu, acrescente uma linha em [`APPS`] (e o ícone
//! `launch_<nome>.jpg` em `user/ui_assets/`). O `home` desenha o menu e as teclas a partir
//! daqui; as posições 13 e 14 são do Reiniciar e do Desligar.

/// Um aplicativo do menu.
pub struct AppInfo {
    pub name: &'static str,
    pub path: &'static str,
    /// Posição da tecla no D6 (0 = canto superior esquerdo).
    pub pos: usize,
    pub icon: &'static [u8],
    /// O app de screenshot não troca a cópia da tela guardada ao fechar (senão a
    /// próxima captura pegaria a tela dele mesmo).
    pub keeps_screen: bool,
}

pub const APPS: [AppInfo; 11] = [
    AppInfo { name: "Calculadora", path: "/BIN/CALC", pos: 0, icon: crate::icon!("launch_calc"), keeps_screen: false },
    AppInfo { name: "Screenshot", path: "/BIN/SHOT", pos: 1, icon: crate::icon!("launch_shot"), keeps_screen: true },
    AppInfo { name: "Monitor MIDI", path: "/BIN/MIDIMON", pos: 2, icon: crate::icon!("launch_midi"), keeps_screen: false },
    AppInfo { name: "Shell (manutencao)", path: "/BIN/SH", pos: 3, icon: crate::icon!("launch_shell"), keeps_screen: false },
    AppInfo { name: "NAM bench", path: "/BIN/NAMBENCH", pos: 4, icon: crate::icon!("launch_nambench"), keeps_screen: false },
    AppInfo { name: "File Commander", path: "/BIN/FC", pos: 5, icon: crate::icon!("launch_fc"), keeps_screen: false },
    AppInfo { name: "Graficos (demo)", path: "/BIN/GFXDEMO", pos: 6, icon: crate::icon!("launch_gfxdemo"), keeps_screen: false },
    AppInfo { name: "Showcase grafico", path: "/BIN/SHOWCASE", pos: 7, icon: crate::icon!("launch_showcase"), keeps_screen: false },
    AppInfo { name: "Painel do sistema", path: "/BIN/SYSMON", pos: 8, icon: crate::icon!("launch_sysmon"), keeps_screen: false },
    AppInfo { name: "Analisador de audio", path: "/BIN/ESPECTRO", pos: 9, icon: crate::icon!("launch_espectro"), keeps_screen: false },
    AppInfo { name: "Ray tracer (threads)", path: "/BIN/RAYTRACE", pos: 10, icon: crate::icon!("launch_raytrace"), keeps_screen: false },
];

/// Teclas do menu para reiniciar e desligar (pedem confirmação).
pub const POS_REBOOT: usize = 13;
pub const POS_OFF: usize = 14;
pub const ICON_REBOOT: &[u8] = crate::icon!("launch_reboot");
pub const ICON_OFF: &[u8] = crate::icon!("launch_off");
