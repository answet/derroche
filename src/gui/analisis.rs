use iced::{
    Alignment, Background, Border, Color, Element, Length, border,
    widget::{button, column, container, row, scrollable, stack, text, text_input, tooltip, Space},
};

use crate::estilos;
use super::componentes;
use crate::formato::{
    formatear_monto, formatear_monto_corto, formatear_participacion,
    formatear_variacion, nombre_mes, numero_mes, periodo_anterior, periodo_siguiente,
};
use crate::models::{GastoDetalle, GastoPorCategoria, GastoPorPersona, IngresoMensual, TotalMensual};
use super::gastos::{monto_editable, parsear_monto};

#[derive(Debug, Clone)]
pub enum Message {
    MesSeleccionado(String),
    AnioSeleccionado(i32),
    MesAnterior,
    MesSiguiente,
    IngresoCambiado(String),
    GuardarIngreso,
}

pub struct Estado {
    pub mes: u32, pub anio: i32,
    pub total_mes: f64, pub total_mes_anterior: f64, pub diferencia_mes: Option<f64>,
    pub mayor_gasto: Option<GastoDetalle>,
    pub totales_mensuales: Vec<TotalMensual>,
    pub gastos_por_categoria: Vec<GastoPorCategoria>,
    pub gastos_por_persona: Vec<GastoPorPersona>,
    pub ingresos: Vec<IngresoMensual>,
    /// Texto del campo; queda vacío si el mes usa el ingreso de uno anterior.
    pub ingreso: String,
    pub error_ingreso: Option<String>,
    pub error: Option<String>,
}

impl Default for Estado {
    fn default() -> Self {
        Self { mes: 8, anio: 2026, total_mes: 0.0, total_mes_anterior: 0.0,
            diferencia_mes: None, mayor_gasto: None, totales_mensuales: Vec::new(),
            gastos_por_categoria: Vec::new(), gastos_por_persona: Vec::new(),
            ingresos: Vec::new(), ingreso: String::new(), error_ingreso: None, error: None }
    }
}

impl Estado {
    pub fn cargar_ingresos(&mut self, ingresos: Vec<IngresoMensual>) {
        self.ingreso = ingresos.iter()
            .find(|ingreso| ingreso.mes == self.mes && ingreso.anio == self.anio)
            .map(|ingreso| monto_editable(ingreso.monto))
            .unwrap_or_default();
        self.ingresos = ingresos;
        self.error_ingreso = None;
    }
}

/// Último ingreso cargado hasta ese mes. `ingresos` debe estar en orden cronológico.
fn ingreso_vigente(ingresos: &[IngresoMensual], mes: u32, anio: i32) -> Option<&IngresoMensual> {
    ingresos.iter().rev().find(|ingreso| (ingreso.anio, ingreso.mes) <= (anio, mes))
}

/// Un campo vacío quita el ingreso del mes.
pub fn validar_ingreso(entrada: &str) -> Result<Option<f64>, String> {
    if entrada.trim().is_empty() { return Ok(None); }
    parsear_monto(entrada).map(Some)
}

pub fn update(estado: &mut Estado, mensaje: Message) {
    if !matches!(mensaje, Message::IngresoCambiado(_) | Message::GuardarIngreso) {
        // El texto pertenece al mes que se deja de mostrar.
        estado.ingreso.clear();
    }
    estado.error_ingreso = None;

    match mensaje {
        Message::MesSeleccionado(mes) => {
            if let Some(numero) = numero_mes(&mes) { estado.mes = numero; }
        }
        Message::AnioSeleccionado(anio) => estado.anio = anio,
        Message::MesAnterior => (estado.mes, estado.anio) = periodo_anterior(estado.mes, estado.anio),
        Message::MesSiguiente => (estado.mes, estado.anio) = periodo_siguiente(estado.mes, estado.anio),
        Message::IngresoCambiado(ingreso) => estado.ingreso = ingreso,
        // `app::update` intercepta esta operación porque accede a la base.
        Message::GuardarIngreso => {}
    }
}

pub fn view(estado: &Estado) -> Element<'_, Message> {
    let nombre = nombre_mes(estado.mes).unwrap_or("").to_lowercase();

    let encabezado = row![
        column![
            texto_principal("Análisis", 26).font(estilos::negrita()),
            texto_secundario(format!("Cómo gastaste en {nombre} y a lo largo de {}.", estado.anio), 14),
        ]
        .spacing(4),
        Space::new().width(Length::Fill),
        componentes::selector_periodo(
            estado.mes,
            estado.anio,
            Message::MesSeleccionado,
            Message::AnioSeleccionado,
            Message::MesAnterior,
            Message::MesSiguiente,
        ),
    ]
    .align_y(Alignment::Center);

    // Los datos en memoria pueden ser de otro mes, por lo que no se muestran junto al error.
    if let Some(error) = &estado.error {
        return fondo(column![
            encabezado,
            text(format!("No se pudo cargar el análisis: {error}")).color(estilos::TEXTO_ERROR),
        ].spacing(20).into());
    }

    let (mes_anterior, anio_anterior) = periodo_anterior(estado.mes, estado.anio);
    let mut nombre_anterior = nombre_mes(mes_anterior).unwrap_or("").to_lowercase();
    if anio_anterior != estado.anio {
        nombre_anterior = format!("{nombre_anterior} de {anio_anterior}");
    }

    let cambio_mensual = match estado.diferencia_mes {
        Some(diferencia) => {
            // Gastar menos que el mes anterior es la buena noticia.
            let (flecha, color) = if diferencia > 0.0 {
                ("↑ ", estilos::ANALISIS_EXCEDENTE)
            } else if diferencia < 0.0 {
                ("↓ ", estilos::VERDE)
            } else {
                ("", estilos::ANALISIS_TEXTO_PRINCIPAL)
            };

            column![
                texto_principal(format!("{flecha}{}", formatear_variacion(diferencia)), 26)
                    .font(estilos::negrita())
                    .color(color),
                texto_secundario(format!("vs. {} en {nombre_anterior}", formatear_monto(estado.total_mes_anterior)), 13),
            ]
        }
        None => column![
            texto_principal("Sin datos previos", 26).font(estilos::negrita()),
            texto_secundario(format!("No hay gastos en {nombre_anterior}"), 13),
        ],
    }.spacing(6);

    let mayor_gasto = match &estado.mayor_gasto {
        Some(gasto) => column![
            texto_principal(formatear_monto(gasto.monto), 26).font(estilos::negrita()),
            texto_secundario(format!("{} · {}", gasto.descripcion, gasto.categoria), 13),
        ].spacing(6),
        None => column![
            texto_principal("Sin gastos", 26).font(estilos::negrita()),
            texto_secundario("Todavía no hay movimientos", 13),
        ].spacing(6),
    };

    let resumen = row![
        tarjeta_resumen("TOTAL DEL MES", total_del_mes(estado)),
        tarjeta_resumen("INGRESO MENSUAL", campo_ingreso(estado)),
        tarjeta_resumen("MAYOR GASTO", mayor_gasto.into()),
        tarjeta_resumen("CAMBIO MENSUAL", cambio_mensual.into()),
    ].spacing(16).width(Length::Fill);

    let titulo_categorias = match estado.gastos_por_categoria.len() {
        0 => "Por categoría".to_string(),
        cantidad => format!("Por categoría ({cantidad})"),
    };

    let contenido = row![
        panel_evolucion(estado).width(Length::FillPortion(3)),
        column![
            panel(titulo_categorias, "Cómo se distribuyó el total del mes.", grafico_categorias(estado))
                .height(Length::FillPortion(3)),
            panel("Por persona", "Participación de cada persona este mes.", grafico_personas(estado))
                .height(Length::FillPortion(2)),
        ].spacing(16).width(Length::FillPortion(2)),
    ].spacing(16).height(Length::Fill);

    fondo(column![encabezado, resumen, contenido].spacing(20).into())
}

fn fondo(contenido: Element<'_, Message>) -> Element<'_, Message> {
    container(contenido)
        .width(Length::Fill).height(Length::Fill).padding(24)
        .style(|_theme| container::Style { background: Some(Background::Color(estilos::FONDO_ANALISIS)), ..Default::default() })
        .into()
}

fn texto_principal<'a>(contenido: impl iced::widget::text::IntoFragment<'a>, tamano: u32) -> iced::widget::Text<'a> {
    text(contenido).size(tamano).color(estilos::ANALISIS_TEXTO_PRINCIPAL)
}

fn texto_secundario<'a>(contenido: impl iced::widget::text::IntoFragment<'a>, tamano: u32) -> iced::widget::Text<'a> {
    text(contenido).size(tamano).color(estilos::ANALISIS_TEXTO_SECUNDARIO)
}

fn barra_progreso<'a>(porcion: u16, color: Color, alto: f32) -> Element<'a, Message> {
    let mut barra = row![container(text("")).width(Length::FillPortion(porcion)).height(Length::Fixed(alto))
        .style(move |_theme| container::Style { background: Some(Background::Color(color)), border: Border { radius: (alto / 2.0).into(), ..Border::default() }, ..Default::default() })];
    if porcion < PORCIONES_BARRA {
        barra = barra.push(Space::new().width(Length::FillPortion(PORCIONES_BARRA - porcion)));
    }
    container(barra)
        .height(Length::Fixed(alto)).width(Length::Fill)
        .style(move |_theme| container::Style { background: Some(Background::Color(estilos::ANALISIS_BARRA_FONDO)), border: Border { radius: (alto / 2.0).into(), ..Border::default() }, ..Default::default() })
        .into()
}

fn total_del_mes(estado: &Estado) -> Element<'_, Message> {
    let total = texto_principal(formatear_monto(estado.total_mes), 26).font(estilos::negrita());
    match ingreso_vigente(&estado.ingresos, estado.mes, estado.anio).filter(|ingreso| ingreso.monto > 0.0) {
        None => column![total, texto_secundario("Sin ingreso cargado", 13)].spacing(6).into(),
        Some(ingreso) => {
            let disponible = ingreso.monto - estado.total_mes;
            let (detalle, color) = if disponible < 0.0 {
                (format!("{} sobre tu ingreso", formatear_monto(-disponible)), estilos::ANALISIS_EXCEDENTE)
            } else {
                (format!("Quedan {} ({} usado)",
                    formatear_monto(disponible), formatear_participacion(estado.total_mes, ingreso.monto)), estilos::ANALISIS_ACENTO)
            };
            column![
                total,
                texto_secundario(detalle, 13),
                barra_progreso(porcion_barra(estado.total_mes.min(ingreso.monto), ingreso.monto), color, 6.0),
            ].spacing(6).into()
        }
    }
}

fn campo_ingreso(estado: &Estado) -> Element<'_, Message> {
    let vigente = ingreso_vigente(&estado.ingresos, estado.mes, estado.anio);
    let sugerencia = vigente.map(|ingreso| formatear_monto(ingreso.monto)).unwrap_or_else(|| "Ej.: 500.000".to_string());
    let campo = row![
        text_input(&sugerencia, &estado.ingreso)
            .on_input(Message::IngresoCambiado).on_submit(Message::GuardarIngreso)
            .size(16).padding([6, 10]).style(estilos::estilo_campo),
        button(text("Guardar").size(14).font(estilos::negrita())).padding([7, 12]).on_press(Message::GuardarIngreso)
            .style(estilos::estilo_boton_azul),
    ].spacing(8).align_y(Alignment::Center);

    let detalle = match (&estado.error_ingreso, vigente) {
        (Some(error), _) => text(error).size(13).color(estilos::TEXTO_ERROR),
        (None, None) => texto_secundario("Regirá desde este mes", 13),
        (None, Some(ingreso)) if (ingreso.mes, ingreso.anio) == (estado.mes, estado.anio) =>
            texto_secundario("Rige desde este mes", 13),
        (None, Some(ingreso)) => texto_secundario(format!("Rige desde {} de {}",
            nombre_mes(ingreso.mes).unwrap_or("").to_lowercase(), ingreso.anio), 13),
    };
    column![campo, detalle].spacing(6).into()
}

fn tarjeta_resumen<'a>(titulo: &'a str, detalle: Element<'a, Message>) -> Element<'a, Message> {
    container(column![texto_secundario(titulo, 12).font(estilos::negrita()), detalle].spacing(10))
        .width(Length::FillPortion(1)).padding(18).style(estilos::estilo_tarjeta).into()
}

fn encabezado_panel<'a>(titulo: impl iced::widget::text::IntoFragment<'a>, subtitulo: impl iced::widget::text::IntoFragment<'a>) -> iced::widget::Column<'a, Message> {
    column![texto_principal(titulo, 18).font(estilos::negrita()), texto_secundario(subtitulo, 12)].spacing(4)
}

fn panel<'a>(titulo: impl iced::widget::text::IntoFragment<'a>, subtitulo: &'a str, contenido: Element<'a, Message>) -> iced::widget::Container<'a, Message> {
    container(column![encabezado_panel(titulo, subtitulo), contenido].spacing(8))
        .width(Length::Fill).height(Length::Fill).padding(20).style(estilos::estilo_tarjeta)
}

fn item_leyenda<'a>(muestra: Element<'a, Message>, nombre: &'a str) -> Element<'a, Message> {
    row![muestra, texto_secundario(nombre, 12)].spacing(6).align_y(Alignment::Center).into()
}

fn muestra_color<'a>(color: Color, ancho: f32, alto: f32) -> Element<'a, Message> {
    container(Space::new()).width(Length::Fixed(ancho)).height(Length::Fixed(alto))
        .style(move |_theme| container::Style { background: Some(Background::Color(color)), border: Border { radius: 2.0.into(), ..Border::default() }, ..Default::default() })
        .into()
}

fn panel_evolucion(estado: &Estado) -> iced::widget::Container<'_, Message> {
    let valores = totales_del_anio(&estado.totales_mensuales, estado.anio);
    let ingresos = ingresos_del_anio(&estado.ingresos, estado.anio);
    let con_ingreso = ingresos.iter().any(Option::is_some);

    let subtitulo = if con_ingreso {
        format!("Gastos de cada mes de {} frente a tu ingreso.", estado.anio)
    } else {
        format!("Gastos de cada mes de {}.", estado.anio)
    };

    let mut leyenda = row![item_leyenda(muestra_color(estilos::ANALISIS_ACENTO, 10.0, 10.0), "Mes elegido")]
        .spacing(16).align_y(Alignment::Center);
    if con_ingreso {
        leyenda = leyenda
            .push(item_leyenda(muestra_color(estilos::ANALISIS_INGRESO, 16.0, 2.0), "Ingreso"))
            .push(item_leyenda(muestra_color(estilos::ANALISIS_EXCEDENTE, 10.0, 10.0), "Excedente"));
    }

    let gastado: f64 = valores.iter().sum();
    let meses_con_gastos = valores.iter().filter(|valor| **valor > 0.0).count();
    let promedio = if meses_con_gastos == 0 { 0.0 } else { gastado / meses_con_gastos as f64 };

    let tercera_cifra = if con_ingreso {
        let con_dato = valores.iter().zip(&ingresos).filter_map(|(valor, ingreso)| ingreso.map(|ingreso| (*valor, ingreso)));
        let meses_ingreso = con_dato.clone().count();
        let excedidos = con_dato.filter(|(valor, ingreso)| valor > ingreso).count();
        let color = if excedidos > 0 { estilos::ANALISIS_EXCEDENTE } else { estilos::VERDE };
        cifra("Meses sobre el ingreso", format!("{excedidos} de {meses_ingreso}"), color)
    } else {
        let (indice, maximo) = valores.iter().copied().enumerate()
            .fold((0, 0.0_f64), |mejor, actual| if actual.1 > mejor.1 { actual } else { mejor });
        let valor = if maximo > 0.0 {
            format!("{} · {}", nombre_mes(indice as u32 + 1).unwrap_or(""), formatear_monto(maximo))
        } else {
            "Sin gastos".to_string()
        };
        cifra("Mes más alto", valor, estilos::ANALISIS_TEXTO_PRINCIPAL)
    };

    let cifras = row![
        cifra(format!("Gastado en {}", estado.anio), formatear_monto(gastado), estilos::ANALISIS_TEXTO_PRINCIPAL),
        cifra("Promedio por mes con gastos", formatear_monto(promedio.round()), estilos::ANALISIS_TEXTO_PRINCIPAL),
        tercera_cifra,
    ].spacing(16);

    container(column![
        row![encabezado_panel("Evolución anual", subtitulo), Space::new().width(Length::Fill), leyenda].align_y(Alignment::Start),
        grafico_evolucion(estado),
        container(Space::new()).width(Length::Fill).height(Length::Fixed(1.0))
            .style(|_theme| container::Style { background: Some(Background::Color(estilos::ANALISIS_BORDE)), ..Default::default() }),
        cifras,
    ].spacing(10))
        .width(Length::Fill).height(Length::Fill).padding(20).style(estilos::estilo_tarjeta)
}

fn cifra<'a>(nombre: impl iced::widget::text::IntoFragment<'a>, valor: String, color: Color) -> Element<'a, Message> {
    column![texto_secundario(nombre, 12), texto_principal(valor, 16).font(estilos::negrita()).color(color)]
        .spacing(2).width(Length::FillPortion(1)).into()
}

fn totales_del_anio(totales: &[TotalMensual], anio: i32) -> Vec<f64> {
    (1..=12).map(|mes| totales.iter().find(|item| item.anio == anio && item.mes == mes)
        .map(|item| item.total).unwrap_or(0.0)).collect()
}

fn ingresos_del_anio(ingresos: &[IngresoMensual], anio: i32) -> Vec<Option<f64>> {
    // Un ingreso de cero no tiene línea que mostrar.
    (1..=12).map(|mes| ingreso_vigente(ingresos, mes, anio)
        .map(|ingreso| ingreso.monto).filter(|monto| *monto > 0.0)).collect()
}

/// Los nombres completos no entran en el ancho de una barra.
fn abreviatura_mes(mes: u32) -> String {
    nombre_mes(mes).unwrap_or("").chars().take(3).collect()
}

fn grafico_evolucion(estado: &Estado) -> Element<'_, Message> {
    let valores = totales_del_anio(&estado.totales_mensuales, estado.anio);
    let ingresos = ingresos_del_anio(&estado.ingresos, estado.anio);
    // Gastos e ingresos comparten la escala para poder compararlos.
    let maximo = valores.iter().copied().chain(ingresos.iter().flatten().copied()).fold(0.0_f64, f64::max);
    let mut barras = row![].spacing(6).height(Length::Fill);
    for (indice, (valor, ingreso)) in valores.into_iter().zip(ingresos).enumerate() {
        let mes = (indice + 1) as u32;
        let seleccionado = mes == estado.mes;
        let lleno = porcion_barra(valor, maximo);
        // Lo gastado por encima del ingreso se pinta aparte, desde la línea hacia arriba.
        let excedente = ingreso.map_or(0, |ingreso| lleno.saturating_sub(porcion_barra(ingreso, maximo)));
        let alto_barra = if valor > 0.0 { Length::FillPortion(lleno - excedente) } else { Length::Fixed(6.0) };
        let (color, color_excedente) = if seleccionado {
            (estilos::ANALISIS_ACENTO, estilos::ANALISIS_EXCEDENTE)
        } else {
            (estilos::ANALISIS_BARRA_FONDO, estilos::ANALISIS_EXCEDENTE_SUAVE)
        };
        let mut columna = column![].width(Length::Fill).height(Length::Fill);
        if lleno < PORCIONES_BARRA {
            columna = columna.push(Space::new().height(Length::FillPortion(PORCIONES_BARRA - lleno)));
        }
        let radio_base = if excedente > 0 {
            columna = columna.push(tramo_barra(Length::FillPortion(excedente), color_excedente, border::top(5.0)));
            border::bottom(5.0)
        } else {
            border::radius(5.0)
        };
        let mut area = stack![columna.push(tramo_barra(alto_barra, color, radio_base))].width(Length::Fill).height(Length::Fill);
        if let Some(ingreso) = ingreso {
            area = area.push(linea_ingreso(porcion_barra(ingreso, maximo)));
        }
        // El monto va debajo del mes para que la línea de ingreso nunca lo tape.
        let monto = if valor > 0.0 { formatear_monto_corto(valor) } else { String::new() };
        let columna_mes = column![
            area,
            text(abreviatura_mes(mes)).size(11).color(if seleccionado { estilos::ANALISIS_ACENTO } else { estilos::ANALISIS_TEXTO_SECUNDARIO }),
            texto_secundario(monto, 11),
        ].width(Length::Fill).height(Length::Fill).align_x(Alignment::Center).spacing(6);
        barras = barras.push(container(
            tooltip(columna_mes, detalle_mes(mes, valor, ingreso), tooltip::Position::FollowCursor),
        ).width(Length::FillPortion(1)).height(Length::Fill));
    }
    container(barras).height(Length::Fill).width(Length::Fill).padding([18, 0]).into()
}

fn tramo_barra<'a>(alto: Length, color: Color, radio: border::Radius) -> Element<'a, Message> {
    container(text("")).width(Length::Fill).height(alto)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(color)),
            border: Border { radius: radio, ..Border::default() }, ..Default::default()
        }).into()
}

fn linea_ingreso<'a>(altura: u16) -> Element<'a, Message> {
    let mut columna = column![].width(Length::Fill).height(Length::Fill);
    if altura < PORCIONES_BARRA {
        columna = columna.push(Space::new().height(Length::FillPortion(PORCIONES_BARRA - altura)));
    }
    columna
        // El margen del color del panel separa la línea de la barra que cruza.
        .push(container(tramo_barra(Length::Fixed(3.0), estilos::ANALISIS_INGRESO, border::radius(0.0)))
            .padding([2, 0])
            .style(|_theme| container::Style { background: Some(Background::Color(estilos::ANALISIS_TARJETA)), ..Default::default() }))
        .push(Space::new().height(Length::FillPortion(altura)))
        .into()
}

fn detalle_mes<'a>(mes: u32, gastado: f64, ingreso: Option<f64>) -> Element<'a, Message> {
    let mut detalle = column![
        texto_principal(nombre_mes(mes).unwrap_or(""), 14),
        texto_secundario(format!("Gastos: {}", formatear_monto(gastado)), 12),
    ].spacing(4);
    if let Some(ingreso) = ingreso {
        detalle = detalle
            .push(texto_secundario(format!("Ingreso: {}", formatear_monto(ingreso)), 12))
            .push(texto_secundario(format!("Diferencia: {}", formatear_monto(ingreso - gastado)), 12));
    }
    container(detalle).padding(10).style(|_theme| container::Style {
        background: Some(Background::Color(estilos::FONDO_BARRA_SUPERIOR)),
        border: Border { color: estilos::ANALISIS_BORDE, width: 1.0, radius: 8.0.into() },
        ..Default::default()
    }).into()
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
        filas = filas.push(row![
            container(texto_principal(nombre, 14).wrapping(iced::widget::text::Wrapping::None)).width(Length::Fixed(112.0)).clip(true),
            barra_progreso(lleno, color, 8.0),
            container(texto_secundario(format!("{} · {}", formatear_monto(total), formatear_participacion(total, suma)), 12))
                .width(Length::Fixed(128.0)).align_right(Length::Fixed(128.0)),
        ].spacing(12).align_y(Alignment::Center));
    }
    scrollable(filas).spacing(8).height(Length::Fill).into()
}

#[cfg(test)]
mod tests {
    use super::{
        Estado, Message, abreviatura_mes, ingresos_del_anio, periodo_anterior, periodo_siguiente,
        porcion_barra, update, validar_ingreso,
    };
    use crate::models::IngresoMensual;

    fn ingreso(mes: u32, anio: i32, monto: f64) -> IngresoMensual {
        IngresoMensual { mes, anio, monto }
    }

    #[test]
    fn el_ingreso_rige_hasta_el_siguiente_cargado() {
        let ingresos = [ingreso(11, 2025, 100.0), ingreso(3, 2026, 150.0), ingreso(6, 2026, 0.0)];

        assert_eq!(ingresos_del_anio(&ingresos, 2024), vec![None; 12]);
        let anio = ingresos_del_anio(&ingresos, 2026);
        assert_eq!(anio[..6], [Some(100.0), Some(100.0), Some(150.0), Some(150.0), Some(150.0), None]);
    }

    #[test]
    fn el_campo_solo_muestra_el_ingreso_propio_del_mes() {
        let mut estado = Estado { mes: 3, anio: 2026, ..Estado::default() };
        estado.cargar_ingresos(vec![ingreso(3, 2026, 150.0)]);
        assert_eq!(estado.ingreso, "150,00");

        update(&mut estado, Message::MesSiguiente);
        assert!(estado.ingreso.is_empty());
        estado.cargar_ingresos(vec![ingreso(3, 2026, 150.0)]);
        assert!(estado.ingreso.is_empty());
    }

    #[test]
    fn un_ingreso_vacio_se_quita_y_uno_invalido_se_rechaza() {
        assert_eq!(validar_ingreso("  "), Ok(None));
        assert_eq!(validar_ingreso("1.500,50"), Ok(Some(1500.5)));
        assert!(validar_ingreso("abc").is_err());
    }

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
