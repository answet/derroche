use iced::{Background, Border, Color, Shadow, Theme};
use iced::overlay::menu;
use iced::widget::{button, container, pick_list, text_input};

// ==================================================
// BARRA SUPERIOR
// ==================================================

pub const FONDO_BARRA_SUPERIOR: Color =
    Color::from_rgb8(46, 52, 64);

// ==================================================
// MENSAJES
// ==================================================

pub const TEXTO_ERROR: Color =
    Color::from_rgb8(191, 97, 106);

// ==================================================
// SELECTORES
// ==================================================

pub fn estilo_menu_selector(_theme: &Theme) -> menu::Style {
    menu::Style {
        text_color: TEXTO,
        background: Background::Color(TARJETA),
        border: Border { color: BORDE, width: 1.0, radius: 8.0.into() },
        selected_text_color: TEXTO,
        selected_background: Background::Color(BORDE),
        shadow: Shadow::default(),
    }
}

// ==================================================
// ANÁLISIS
// ==================================================

pub const FONDO_ANALISIS: Color =
    Color::from_rgb8(67, 76, 94);

pub const ANALISIS_TARJETA: Color = Color::from_rgb8(59, 66, 82);
pub const ANALISIS_BORDE: Color = Color::from_rgb8(76, 86, 106);
pub const ANALISIS_TEXTO_PRINCIPAL: Color = Color::from_rgb8(236, 239, 244);
pub const ANALISIS_TEXTO_SECUNDARIO: Color = Color::from_rgb8(180, 190, 205);
pub const ANALISIS_ACENTO: Color = Color::from_rgb8(136, 192, 208);
pub const ANALISIS_ACENTO_SUAVE: Color = Color::from_rgb8(163, 190, 140);
pub const ANALISIS_BARRA_FONDO: Color = Color::from_rgb8(76, 86, 106);
pub const ANALISIS_INGRESO: Color = Color::from_rgb8(236, 239, 244);
pub const ANALISIS_EXCEDENTE: Color = Color::from_rgb8(208, 92, 102);
pub const ANALISIS_EXCEDENTE_SUAVE: Color = Color::from_rgb8(142, 82, 95);


// ==================================================
// CONFIGURACIÓN
// ==================================================

pub const FONDO_CONFIGURACION: Color =
    Color::from_rgb8(67, 76, 94);


// --------------------------------------------------
// Configuración - Botones
// --------------------------------------------------

pub const BOTONES_CONFIGURACION_AGREGAR: Color =
    Color::from_rgb8(94, 129, 172);

pub const TEXTO_CONFIGURACION_AGREGAR: Color =
    Color::from_rgb8(229, 233, 240);

pub const BOTONES_CONFIGURACION_ELIMINAR: Color =
    Color::from_rgb8(191, 97, 106);

pub const TEXTO_CONFIGURACION_ELIMINAR: Color =
    Color::from_rgb8(229, 233, 240);

pub fn estilo_boton_configuracion_agregar(
    _theme: &Theme,
    _status: button::Status,
) -> button::Style {
    button::Style {
        background: Some(Background::Color(BOTONES_CONFIGURACION_AGREGAR)),
        text_color: TEXTO_CONFIGURACION_AGREGAR,
        ..Default::default()
    }
}

pub fn estilo_boton_configuracion_eliminar(
    _theme: &Theme,
    _status: button::Status,
) -> button::Style {
    button::Style {
        background: Some(Background::Color(BOTONES_CONFIGURACION_ELIMINAR)),
        text_color: TEXTO_CONFIGURACION_ELIMINAR,
        ..Default::default()
    }
}


// --------------------------------------------------
// Configuración - Listas
// --------------------------------------------------

pub const BOTON_CONFIGURACION_LISTA: Color =
    Color::from_rgb8(59, 66, 82);

pub const BOTON_CONFIGURACION_LISTA_TEXTO: Color =
    Color::from_rgb8(229, 233, 240);


// ==================================================
// DISEÑO COMPARTIDO (Gastos y Análisis)
// ==================================================

pub const FONDO: Color = Color::from_rgb8(67, 76, 94);
pub const TARJETA: Color = Color::from_rgb8(59, 66, 82);
pub const TARJETA_ALTERNA: Color = Color::from_rgb8(63, 71, 88);
pub const FILA_RESALTADA: Color = Color::from_rgb8(70, 79, 98);
pub const BORDE: Color = Color::from_rgb8(76, 86, 106);
pub const CAMPO: Color = Color::from_rgb8(46, 52, 64);
pub const TEXTO: Color = Color::from_rgb8(236, 239, 244);
pub const TEXTO_SUAVE: Color = Color::from_rgb8(216, 222, 233);
pub const TEXTO_TENUE: Color = Color::from_rgb8(154, 165, 184);
pub const ACENTO: Color = Color::from_rgb8(136, 192, 208);
pub const AZUL: Color = Color::from_rgb8(94, 129, 172);
pub const ROJO: Color = Color::from_rgb8(191, 97, 106);
pub const VERDE: Color = Color::from_rgb8(163, 190, 140);

/// Colores que identifican a cada categoría en la tabla de gastos.
pub const COLORES_CATEGORIAS: [Color; 8] = [
    Color::from_rgb8(163, 190, 140),
    Color::from_rgb8(129, 161, 193),
    Color::from_rgb8(235, 203, 139),
    Color::from_rgb8(208, 135, 112),
    Color::from_rgb8(180, 142, 173),
    Color::from_rgb8(136, 192, 208),
    Color::from_rgb8(143, 188, 187),
    Color::from_rgb8(191, 97, 106),
];

pub fn negrita() -> iced::Font {
    iced::Font { weight: iced::font::Weight::Semibold, ..iced::Font::DEFAULT }
}

pub fn estilo_tarjeta(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(TARJETA)),
        border: Border { color: BORDE, width: 1.0, radius: 12.0.into() },
        ..Default::default()
    }
}

/// Contenedor con aspecto de campo, para envolver un campo sin borde propio.
pub fn estilo_caja_campo(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(TARJETA)),
        border: Border { color: BORDE, width: 1.0, radius: 8.0.into() },
        ..Default::default()
    }
}

pub fn estilo_campo(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let enfocado = matches!(status, text_input::Status::Focused { .. });
    text_input::Style {
        background: Background::Color(CAMPO),
        border: Border { color: if enfocado { ACENTO } else { BORDE }, width: 1.0, radius: 8.0.into() },
        icon: TEXTO_TENUE,
        placeholder: TEXTO_TENUE,
        value: TEXTO,
        selection: AZUL,
    }
}

pub fn estilo_campo_sin_borde(_theme: &Theme, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: TEXTO_TENUE,
        placeholder: TEXTO_TENUE,
        value: TEXTO,
        selection: AZUL,
    }
}

pub fn estilo_selector(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let abierto = matches!(status, pick_list::Status::Opened { .. });
    pick_list::Style {
        text_color: TEXTO,
        background: Background::Color(CAMPO),
        placeholder_color: TEXTO_TENUE,
        handle_color: TEXTO_TENUE,
        border: Border { color: if abierto { ACENTO } else { BORDE }, width: 1.0, radius: 8.0.into() },
    }
}

/// Selector sobre una tarjeta, como el del período.
pub fn estilo_selector_tarjeta(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    pick_list::Style {
        background: Background::Color(TARJETA),
        ..estilo_selector(theme, status)
    }
}

fn resaltado(color: Color, status: button::Status) -> Color {
    match status {
        button::Status::Hovered => Color { a: 0.85, ..color },
        button::Status::Pressed => Color { a: 0.7, ..color },
        _ => color,
    }
}

pub fn estilo_boton_primario(_theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(resaltado(ACENTO, status))),
        text_color: CAMPO,
        border: Border { radius: 8.0.into(), ..Border::default() },
        ..Default::default()
    }
}

pub fn estilo_boton_peligro(_theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(resaltado(ROJO, status))),
        text_color: TEXTO,
        border: Border { radius: 8.0.into(), ..Border::default() },
        ..Default::default()
    }
}

pub fn estilo_boton_azul(_theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(resaltado(AZUL, status))),
        text_color: TEXTO,
        border: Border { radius: 6.0.into(), ..Border::default() },
        ..Default::default()
    }
}

pub fn estilo_boton_secundario(_theme: &Theme, status: button::Status) -> button::Style {
    let fondo = if matches!(status, button::Status::Hovered | button::Status::Pressed) { BORDE } else { TARJETA };
    button::Style {
        background: Some(Background::Color(fondo)),
        text_color: TEXTO_SUAVE,
        border: Border { color: BORDE, width: 1.0, radius: 8.0.into() },
        ..Default::default()
    }
}

pub fn estilo_boton_fantasma(_theme: &Theme, status: button::Status) -> button::Style {
    let texto = if matches!(status, button::Status::Hovered | button::Status::Pressed) { TEXTO } else { TEXTO_TENUE };
    button::Style {
        background: None,
        text_color: texto,
        border: Border { radius: 8.0.into(), ..Border::default() },
        ..Default::default()
    }
}

pub fn estilo_chip(_theme: &Theme, status: button::Status) -> button::Style {
    let fondo = if matches!(status, button::Status::Hovered | button::Status::Pressed) { AZUL } else { BORDE };
    button::Style {
        background: Some(Background::Color(fondo)),
        text_color: TEXTO_SUAVE,
        border: Border { radius: 999.0.into(), ..Border::default() },
        ..Default::default()
    }
}
