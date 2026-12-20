use iced::widget::{svg, Svg};
use iced::Color;

pub const GASTOS: &[u8] = include_bytes!("../../assets/gastos.svg");
pub const ANALISIS: &[u8] = include_bytes!("../../assets/analisis.svg");
pub const CONFIGURACION: &[u8] = include_bytes!("../../assets/configuracion.svg");
pub const BILLETERA: &[u8] = include_bytes!("../../assets/billetera.svg");
pub const DISCO: &[u8] = include_bytes!("../../assets/disco.svg");
pub const EDITAR: &[u8] = include_bytes!("../../assets/editar.svg");
pub const ELIMINAR: &[u8] = include_bytes!("../../assets/eliminar.svg");
pub const BUSCAR: &[u8] = include_bytes!("../../assets/buscar.svg");
pub const AGREGAR: &[u8] = include_bytes!("../../assets/agregar.svg");

pub fn icono<'a>(contenido: &'static [u8], tamano: f32, color: Color) -> Svg<'a> {
    svg(svg::Handle::from_memory(contenido))
        .width(tamano)
        .height(tamano)
        .style(move |_theme, _status| svg::Style { color: Some(color) })
}
