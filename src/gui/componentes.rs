use iced::widget::{button, container, pick_list, row, text};
use iced::{Alignment, Element, Length};

use crate::estilos;
use crate::formato::{MESES, anios_alrededor, nombre_mes};

/// Flechas y selectores de mes y año, compartidos por Gastos y Análisis.
pub fn selector_periodo<'a, M: Clone + 'a>(
    mes: u32,
    anio: i32,
    al_elegir_mes: impl Fn(String) -> M + 'a,
    al_elegir_anio: impl Fn(i32) -> M + 'a,
    anterior: M,
    siguiente: M,
) -> Element<'a, M> {
    let flecha = |simbolo: &'static str, mensaje: M| {
        button(container(text(simbolo).size(20).color(estilos::TEXTO_SUAVE)).center(Length::Fixed(36.0)))
            .padding(0)
            .on_press(mensaje)
            .style(estilos::estilo_boton_secundario)
    };

    row![
        flecha("‹", anterior),
        pick_list(MESES, nombre_mes(mes), move |mes: &str| al_elegir_mes(mes.to_string()))
            .text_size(18)
            .font(estilos::negrita())
            .padding([5, 12])
            .width(Length::Fixed(150.0))
            .style(estilos::estilo_selector_tarjeta)
            .menu_style(estilos::estilo_menu_selector),
        pick_list(anios_alrededor(anio), Some(anio), al_elegir_anio)
            .text_size(18)
            .padding([5, 12])
            .width(Length::Fixed(96.0))
            .style(estilos::estilo_selector_tarjeta)
            .menu_style(estilos::estilo_menu_selector),
        flecha("›", siguiente),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}
