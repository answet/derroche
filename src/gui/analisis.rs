use iced::{
    Alignment, Background, Border, Color, Element, Length,
    widget::{button, column, container, pick_list, row, scrollable, text, Space},
};

use crate::estilos;
use crate::formato::{
    MESES, anios_alrededor, formatear_monto, formatear_monto_corto, formatear_participacion,
    formatear_variacion, nombre_mes, numero_mes,
};
use crate::models::{GastoDetalle, GastoPorCategoria, GastoPorPersona, TotalMensual};

#[derive(Debug, Clone)]
pub enum Message {
    MesSeleccionado(String),
    AnioSeleccionado(i32),
    MesAnterior,
    MesSiguiente,
}

pub struct Estado {
    pub mes: u32, pub anio: i32,
    pub total_mes: f64, pub total_mes_anterior: f64, pub diferencia_mes: Option<f64>,
    pub mayor_gasto: Option<GastoDetalle>,
    pub totales_mensuales: Vec<TotalMensual>,
    pub gastos_por_categoria: Vec<GastoPorCategoria>,
    pub gastos_por_persona: Vec<GastoPorPersona>,
    pub error: Option<String>,
}

impl Default for Estado {
    fn default() -> Self {
        Self { mes: 8, anio: 2026, total_mes: 0.0, total_mes_anterior: 0.0,
            diferencia_mes: None, mayor_gasto: None, totales_mensuales: Vec::new(),
            gastos_por_categoria: Vec::new(), gastos_por_persona: Vec::new(), error: None }
    }
}

pub fn update(estado: &mut Estado, mensaje: Message) {
    match mensaje {
        Message::MesSeleccionado(mes) => {
            if let Some(numero) = numero_mes(&mes) { estado.mes = numero; }
        }
        Message::AnioSeleccionado(anio) => estado.anio = anio,
        Message::MesAnterior => (estado.mes, estado.anio) = periodo_anterior(estado.mes, estado.anio),
        Message::MesSiguiente => (estado.mes, estado.anio) = periodo_siguiente(estado.mes, estado.anio),
    }
}

fn periodo_anterior(mes: u32, anio: i32) -> (u32, i32) {
    if mes <= 1 { (12, anio - 1) } else { (mes - 1, anio) }
}

fn periodo_siguiente(mes: u32, anio: i32) -> (u32, i32) {
    if mes >= 12 { (1, anio + 1) } else { (mes + 1, anio) }
}

fn estilo_selector(_theme: &iced::Theme, _status: pick_list::Status) -> pick_list::Style {
    pick_list::Style {
        text_color: estilos::GASTOS_TEXTO_MES,
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        placeholder_color: estilos::GASTOS_TEXTO_MES,
        handle_color: estilos::GASTOS_TEXTO_MES,
    }
}

fn boton_periodo(simbolo: &str, mensaje: Message) -> button::Button<'_, Message> {
    button(text(simbolo).size(26)).padding([0, 12]).on_press(mensaje)
        .style(|_theme, status| button::Style {
            background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                .then_some(Background::Color(estilos::ANALISIS_TARJETA)),
            text_color: estilos::GASTOS_TEXTO_MES,
            border: Border { radius: 6.0.into(), ..Border::default() },
            ..Default::default()
        })
}

pub fn view(estado: &Estado) -> Element<'_, Message> {
    let selector_periodo = row![
        boton_periodo("‹", Message::MesAnterior),
        pick_list(MESES, nombre_mes(estado.mes), |mes| Message::MesSeleccionado(mes.to_string()))
            .width(Length::Fixed(165.0)).text_size(24)
            .style(estilo_selector).menu_style(estilos::estilo_menu_selector),
        pick_list(anios_alrededor(estado.anio), Some(estado.anio), Message::AnioSeleccionado)
            .width(Length::Fixed(110.0)).text_size(24)
            .style(estilo_selector).menu_style(estilos::estilo_menu_selector),
        boton_periodo("›", Message::MesSiguiente),
    ].spacing(6).align_y(Alignment::Center);

    // Los datos en memoria pueden ser de otro mes, por lo que no se muestran junto al error.
    if let Some(error) = &estado.error {
        return container(column![
            container(selector_periodo).width(Length::Fill).center_x(Length::Fill),
            text(format!("No se pudo cargar el análisis: {error}")).color(estilos::TEXTO_ERROR),
        ].spacing(18))
            .width(Length::Fill).height(Length::Fill).padding(32)
            .style(|_theme| container::Style { background: Some(Background::Color(estilos::FONDO_ANALISIS)), ..Default::default() })
            .into();
    }

    let (mes_anterior, anio_anterior) = periodo_anterior(estado.mes, estado.anio);
    let mut nombre_anterior = nombre_mes(mes_anterior).unwrap_or("").to_lowercase();
    if anio_anterior != estado.anio {
        nombre_anterior = format!("{nombre_anterior} de {anio_anterior}");
    }

    let cambio_mensual = match estado.diferencia_mes {
        Some(diferencia) => column![
            texto_principal(formatear_variacion(diferencia), 25),
            texto_secundario(format!("vs. {} en {nombre_anterior}", formatear_monto(estado.total_mes_anterior)), 14),
        ],
        None => column![
            texto_principal("Sin datos previos", 25),
            texto_secundario(format!("No hay gastos en {nombre_anterior}"), 14),
        ],
    }.spacing(5);

    let mayor_gasto = match &estado.mayor_gasto {
        Some(gasto) => column![
            texto_principal(formatear_monto(gasto.monto), 25),
            texto_secundario(&gasto.descripcion, 14),
        ].spacing(5),
        None => column![
            texto_principal("Sin gastos", 25),
            texto_secundario("Todavía no hay movimientos", 14),
        ].spacing(5),
    };

    let resumen = row![
        tarjeta_resumen("TOTAL DEL MES", Some(formatear_monto(estado.total_mes)), None),
        tarjeta_resumen("MAYOR GASTO", None, Some(mayor_gasto.into())),
        tarjeta_resumen("CAMBIO MENSUAL", None, Some(cambio_mensual.into())),
    ].spacing(16).width(Length::Fill);

    let cabecera = column![
        container(selector_periodo).width(Length::Fill).center_x(Length::Fill),
        resumen,
    ].spacing(18);

    let titulo_categorias = match estado.gastos_por_categoria.len() {
        0 => "Por categoría".to_string(),
        cantidad => format!("Por categoría ({cantidad})"),
    };

    let contenido = row![
        panel("Evolución anual", "El mes seleccionado se destaca en azul.", grafico_evolucion(estado))
            .width(Length::FillPortion(3)),
        column![
            panel(titulo_categorias, "Cómo se distribuyó el total del mes.", grafico_categorias(estado))
                .height(Length::FillPortion(3)),
            panel("Por persona", "Participación de cada persona este mes.", grafico_personas(estado))
                .height(Length::FillPortion(2)),
        ].spacing(16).width(Length::FillPortion(2)),
    ].spacing(16).height(Length::Fill);

    container(column![cabecera, contenido].spacing(26))
        .width(Length::Fill).height(Length::Fill).padding(32)
        .style(|_theme| container::Style { background: Some(Background::Color(estilos::FONDO_ANALISIS)), ..Default::default() })
        .into()
}

fn texto_principal<'a>(contenido: impl iced::widget::text::IntoFragment<'a>, tamano: u32) -> iced::widget::Text<'a> {
    text(contenido).size(tamano).color(estilos::ANALISIS_TEXTO_PRINCIPAL)
}

fn texto_secundario<'a>(contenido: impl iced::widget::text::IntoFragment<'a>, tamano: u32) -> iced::widget::Text<'a> {
    text(contenido).size(tamano).color(estilos::ANALISIS_TEXTO_SECUNDARIO)
}

fn tarjeta_resumen<'a>(titulo: &'a str, valor: Option<String>, contenido: Option<Element<'a, Message>>) -> Element<'a, Message> {
    let detalle = contenido.unwrap_or_else(|| texto_principal(valor.unwrap_or_default(), 27).into());
    container(column![texto_secundario(titulo, 12), detalle].spacing(9))
        .width(Length::FillPortion(1)).padding(18).style(estilo_tarjeta).into()
}

fn panel<'a>(titulo: impl iced::widget::text::IntoFragment<'a>, subtitulo: &'a str, contenido: Element<'a, Message>) -> iced::widget::Container<'a, Message> {
    container(column![texto_principal(titulo, 20), texto_secundario(subtitulo, 13), contenido].spacing(7))
        .width(Length::Fill).height(Length::Fill).padding(20).style(estilo_tarjeta)
}

fn estilo_tarjeta(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(estilos::ANALISIS_TARJETA)),
        border: Border { color: estilos::ANALISIS_BORDE, width: 1.0, radius: 12.0.into() },
        ..Default::default()
    }
}

fn totales_del_anio(totales: &[TotalMensual], anio: i32) -> Vec<f64> {
    (1..=12).map(|mes| totales.iter().find(|item| item.anio == anio && item.mes == mes)
        .map(|item| item.total).unwrap_or(0.0)).collect()
}

/// Los nombres completos no entran en el ancho de una barra.
fn abreviatura_mes(mes: u32) -> String {
    nombre_mes(mes).unwrap_or("").chars().take(3).collect()
}

fn grafico_evolucion(estado: &Estado) -> Element<'_, Message> {
    let valores = totales_del_anio(&estado.totales_mensuales, estado.anio);
    let maximo = valores.iter().copied().fold(0.0_f64, f64::max);
    let mut barras = row![].spacing(6).height(Length::Fill);
    for (indice, valor) in valores.iter().enumerate() {
        let mes = (indice + 1) as u32;
        let seleccionado = mes == estado.mes;
        let lleno = porcion_barra(*valor, maximo);
        let alto_barra = if *valor > 0.0 { Length::FillPortion(lleno) } else { Length::Fixed(6.0) };
        let barra = container(text("")).width(Length::Fill).height(alto_barra)
            .style(move |_theme| container::Style {
                background: Some(Background::Color(if seleccionado { estilos::ANALISIS_ACENTO } else { estilos::ANALISIS_BARRA_FONDO })),
                border: Border { radius: 5.0.into(), ..Border::default() }, ..Default::default()
            });
        let mut columna = column![].width(Length::FillPortion(1)).height(Length::Fill)
            .align_x(Alignment::Center).spacing(6);
        if lleno < PORCIONES_BARRA {
            columna = columna.push(Space::new().height(Length::FillPortion(PORCIONES_BARRA - lleno)));
        }
        if *valor > 0.0 {
            columna = columna.push(texto_secundario(formatear_monto_corto(*valor), 11));
        }
        barras = barras.push(columna.push(barra).push(
            text(abreviatura_mes(mes)).size(11).color(if seleccionado { estilos::ANALISIS_ACENTO } else { estilos::ANALISIS_TEXTO_SECUNDARIO }),
        ));
    }
    container(barras).height(Length::Fill).width(Length::Fill).padding([18, 0]).into()
}

fn grafico_categorias(estado: &Estado) -> Element<'_, Message> {
    lista_distribucion(estado.gastos_por_categoria.iter().map(|item| (&item.categoria, item.total)),
        "Todavía no hay gastos en este período.", estilos::ANALISIS_ACENTO)
}

fn grafico_personas(estado: &Estado) -> Element<'_, Message> {
    lista_distribucion(estado.gastos_por_persona.iter().map(|item| (&item.persona, item.total)),
        "Todavía no hay gastos en este período.", estilos::ANALISIS_ACENTO_SUAVE)
}

const PORCIONES_BARRA: u16 = 1000;

/// Proporción del espacio disponible, para que las barras sean comparables con cualquier tamaño de ventana.
fn porcion_barra(total: f64, referencia: f64) -> u16 {
    if referencia <= 0.0 { return 1; }
    ((total / referencia) * f64::from(PORCIONES_BARRA)).round().clamp(20.0, f64::from(PORCIONES_BARRA)) as u16
}

fn lista_distribucion<'a>(items: impl Iterator<Item = (&'a String, f64)>, vacio: &'a str, color: Color) -> Element<'a, Message> {
    let items: Vec<_> = items.collect();
    if items.is_empty() {
        return container(texto_secundario(vacio, 14)).height(Length::Fill).center_y(Length::Fill).into();
    }
    let suma: f64 = items.iter().map(|(_, total)| *total).sum();
    let mut filas = column![].spacing(12).padding([9, 0]);
    for (nombre, total) in items {
        let lleno = porcion_barra(total, suma);
        let mut barra = row![container(text("")).width(Length::FillPortion(lleno)).height(Length::Fixed(8.0))
            .style(move |_theme| container::Style { background: Some(Background::Color(color)), border: Border { radius: 4.0.into(), ..Border::default() }, ..Default::default() })];
        if lleno < PORCIONES_BARRA {
            barra = barra.push(Space::new().width(Length::FillPortion(PORCIONES_BARRA - lleno)));
        }
        let progreso = container(barra)
            .height(Length::Fixed(8.0)).width(Length::FillPortion(3))
            .style(|_theme| container::Style { background: Some(Background::Color(estilos::ANALISIS_BARRA_FONDO)), border: Border { radius: 4.0.into(), ..Border::default() }, ..Default::default() });
        filas = filas.push(row![
            texto_principal(nombre, 14).width(Length::FillPortion(5)),
            progreso,
            texto_secundario(format!("{} · {}", formatear_monto(total), formatear_participacion(total, suma)), 12).width(Length::FillPortion(6)),
        ].spacing(10).align_y(Alignment::Center));
    }
    scrollable(filas).spacing(8).height(Length::Fill).into()
}

#[cfg(test)]
mod tests {
    use super::{abreviatura_mes, periodo_anterior, periodo_siguiente, porcion_barra};

    #[test]
    fn las_barras_son_proporcionales_a_la_referencia() {
        assert_eq!(porcion_barra(210.0, 210.0), 1000);
        assert_eq!(porcion_barra(105.0, 210.0), 500);
        assert_eq!(porcion_barra(0.01, 210.0), 20);
    }

    #[test]
    fn las_flechas_cruzan_el_cambio_de_anio() {
        assert_eq!(periodo_anterior(1, 2027), (12, 2026));
        assert_eq!(periodo_siguiente(12, 2026), (1, 2027));
        assert_eq!(periodo_anterior(8, 2026), (7, 2026));
        assert_eq!(periodo_siguiente(8, 2026), (9, 2026));
    }

    #[test]
    fn abrevia_los_meses() {
        assert_eq!(abreviatura_mes(9), "Sep");
        assert_eq!(abreviatura_mes(0), "");
    }
}
