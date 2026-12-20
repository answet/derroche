use iced::{Element, Task, Length, Alignment, Background, Color, Border, Theme};
use iced::widget::text::Wrapping;
use iced::widget::{
    column,
    text,
    text_input,
    checkbox,
    pick_list,
    button,
    container,
    row,
    responsive,
    scrollable,
    Space,
    tooltip,
};

use chrono::{Datelike, NaiveDate, Local};
use crate::formato::{
    anios_alrededor, formatear_monto, nombre_mes, numero_mes, periodo_anterior, periodo_siguiente, MESES,
};
use crate::models::{Categoria, Persona, GastoDetalle, Recurrente, RecurrentePendiente, DatosRecurrentes};
use crate::estilos;
use super::{componentes, iconos};

const DIAS: [u32; 31] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
    11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
    21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
    31,
];

/// Opciones del selector de cuotas; 1 es un gasto normal.
const CUOTAS: [u32; 8] = [1, 2, 3, 6, 9, 12, 18, 24];

#[derive(Debug, Clone, Copy, Default)]
pub enum ModoFormulario {
    #[default]
    Nuevo,
    Editar(i32),
    ConfirmarEliminacion,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColumnaOrden {
    Descripcion,
    Monto,
    Persona,
    Categoria,
    Fecha,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DireccionOrden {
    Ascendente,
    Descendente,
}

#[derive(Debug, Clone)]
pub enum Message {
    DiaSeleccionado(u32),
    MesFechaSeleccionado(String),
    AnioSeleccionado(u32),

    MontoCambiado(String),
    DescripcionCambiada(String),
    CategoriaSeleccionada(Categoria),
    PersonaSeleccionada(Persona),
    CuotasSeleccionadas(u32),
    InteresCambiado(String),

    Agregar,
    Limpiar,
    EditarGasto,
    SolicitarEliminarGasto,
    ConfirmarEliminarGasto,
    /// Elimina todas las cuotas de la compra del gasto seleccionado.
    ConfirmarEliminarCompra,
    CancelarEliminarGasto,

    GastoAgregado(Result<(), String>),
    GastoEliminado(Result<(), String>),

    GastosCargados(Result<Vec<GastoDetalle>, String>),

    MesSeleccionado(String),
    AnioListaSeleccionado(i32),
    PeriodoAnterior,
    PeriodoSiguiente,
    BusquedaCambiada(String),
    FiltroPersonaSeleccionado(String),
    GastoSeleccionado(i32),

    GuardarEdicion,
    GastoEditado(Result<(), String>),

    OrdenarPor(ColumnaOrden),

    RecurrentesCargados(Result<DatosRecurrentes, String>),
    /// Carga el recurrente en el período que se está viendo.
    CargarPrevisto(i32),
    /// Omite el recurrente en el período que se está viendo.
    OmitirPrevisto(i32),
    PendienteAlternado(usize, bool),
    PendienteMontoCambiado(usize, String),
    /// Carga los pendientes marcados y omite el resto.
    ConfirmarPendientes,
    /// Cierra el aviso sin decidir: se vuelve a proponer la próxima vez.
    PosponerPendientes,
    PendientesResueltos(Result<(), String>),
}

/// Un gasto recurrente a confirmar, con lo que el usuario eligió.
#[derive(Debug, Clone)]
pub struct PendienteEditable {
    pub pendiente: RecurrentePendiente,
    pub elegido: bool,
    pub monto: String,
}

pub struct Estado {
    pub fecha: String,
    pub monto: String,
    pub descripcion: String,

    pub categoria: Option<Categoria>,
    pub persona: Option<Persona>,

    pub categorias: Vec<Categoria>,
    pub personas: Vec<Persona>,

    pub gastos: Vec<GastoDetalle>,
    pub gasto_seleccionado: Option<i32>,

    pub mes: u32,
    pub anio: u32,

    pub busqueda: String,
    /// `None` muestra los gastos de todas las personas.
    pub filtro_persona: Option<String>,

    pub error: Option<String>,

    pub modo_formulario: ModoFormulario,

    pub columna_orden: ColumnaOrden,
    pub direccion_orden: DireccionOrden,

    pub dia: u32,
    pub mes_fecha: u32,
    pub anio_fecha: u32,

    pub cuotas: u32,
    /// Recargo total en porcentaje; vacío equivale a 0.
    pub interes: String,

    pub pendientes: Vec<PendienteEditable>,
    pub error_pendientes: Option<String>,
    /// Tras "Decidir más tarde", el aviso no se reabre hasta el próximo inicio.
    pub pendientes_pospuestos: bool,
    pub recurrentes: DatosRecurrentes,
}

impl Estado {
    /// Completa la categoría y la persona del formulario con los valores iniciales si faltan.
    pub fn completar_seleccion(&mut self) {
        if self.categoria.is_none() {
            self.categoria = self.categorias.iter().find(|categoria| categoria.nombre == "Sin Categoria").cloned();
        }

        if self.persona.is_none() {
            self.persona = self.personas.iter().find(|persona| persona.nombre == "General").cloned();
        }
    }
}

impl Default for Estado {
    fn default() -> Self {
        let hoy = Local::now().date_naive();

        Self {
            fecha: hoy.format("%d-%m-%Y").to_string(),

            dia: hoy.day(),
            mes_fecha: hoy.month(),
            anio_fecha: hoy.year() as u32,

            monto: String::new(),
            descripcion: String::new(),

            categoria: None,
            persona: None,

            categorias: Vec::new(),
            personas: Vec::new(),

            gastos: Vec::new(),
            gasto_seleccionado: None,

            mes: hoy.month(),
            anio: hoy.year() as u32,

            busqueda: String::new(),
            filtro_persona: None,

            error: None,

            modo_formulario: ModoFormulario::Nuevo,

            columna_orden: ColumnaOrden::Fecha,
            direccion_orden: DireccionOrden::Descendente,

            cuotas: 1,
            interes: String::new(),

            pendientes: Vec::new(),
            error_pendientes: None,
            pendientes_pospuestos: false,
            recurrentes: DatosRecurrentes::default(),
        }
    }
}

pub fn update(estado: &mut Estado, mensaje: Message) -> Task<Message> {
    match mensaje {
        Message::MontoCambiado(monto) => {
            estado.monto = monto;
        }

        Message::DescripcionCambiada(descripcion) => {
            estado.descripcion = descripcion;
        }

        Message::CategoriaSeleccionada(categoria) => {
            estado.categoria = Some(categoria);
        }

        Message::PersonaSeleccionada(persona) => {
            estado.persona = Some(persona);
        }

        Message::CuotasSeleccionadas(cuotas) => {
            estado.cuotas = cuotas;
        }

        Message::InteresCambiado(interes) => {
            estado.interes = interes;
        }

        Message::Agregar => {
            match validar(estado).and_then(|monto| Ok((monto, validar_interes(estado)?))) {
                Ok((monto, interes)) => {
                    estado.error = None;

                    let categoria = estado.categoria.clone().unwrap();
                    let persona = estado.persona.clone().unwrap();

                    let descripcion = estado.descripcion.trim().to_string();
                    let fecha = estado.fecha.clone();
                    let cuotas = estado.cuotas;

                    return Task::perform(
                        async move {
                            if cuotas > 1 {
                                guardar_compra_en_cuotas(
                                    descripcion,
                                    monto,
                                    interes,
                                    cuotas,
                                    fecha,
                                    categoria.id,
                                    persona.id,
                                )
                            } else {
                                guardar_gasto(
                                    descripcion,
                                    monto,
                                    fecha,
                                    categoria.id,
                                    persona.id,
                                )
                            }
                        },
                        Message::GastoAgregado,
                    );
                }

                Err(error) => {
                    estado.error = Some(error);
                }
            }
        }

        Message::GastoAgregado(resultado) => {
            match resultado {
                Ok(()) => {
                    estado.error = None;

                    reiniciar_formulario(estado);

                    estado.modo_formulario = ModoFormulario::Nuevo;

                    return Task::perform(
                        async {
                            cargar_gastos()
                        },
                        Message::GastosCargados,
                    );
                }

                Err(error) => {
                    estado.error = Some(error);
                }
            }
        }

        Message::MesSeleccionado(mes) => {
            if let Some(numero) = numero_mes(&mes) {
                estado.mes = numero;
                estado.gasto_seleccionado = None;
            }
        }

        Message::AnioListaSeleccionado(anio) => {
            if let Ok(anio) = u32::try_from(anio) {
                estado.anio = anio;
                estado.gasto_seleccionado = None;
            }
        }

        Message::PeriodoAnterior | Message::PeriodoSiguiente => {
            let mover = if matches!(mensaje, Message::PeriodoAnterior) { periodo_anterior } else { periodo_siguiente };
            let (mes, anio) = mover(estado.mes, estado.anio as i32);

            if let Ok(anio) = u32::try_from(anio) {
                estado.mes = mes;
                estado.anio = anio;
                estado.gasto_seleccionado = None;
            }
        }

        Message::BusquedaCambiada(busqueda) => {
            estado.busqueda = busqueda;
        }

        Message::FiltroPersonaSeleccionado(persona) => {
            estado.filtro_persona = (persona != TODAS_LAS_PERSONAS).then_some(persona);
        }

        // Volver a elegir la fila seleccionada la deselecciona.
        Message::GastoSeleccionado(id) => {
            estado.gasto_seleccionado = (estado.gasto_seleccionado != Some(id)).then_some(id);
        }

        Message::Limpiar => {
            estado.modo_formulario = ModoFormulario::Nuevo;
            reiniciar_formulario(estado);
            estado.error = None;
        }

        Message::SolicitarEliminarGasto => {
            if estado.gasto_seleccionado.is_some() {
                // Al cancelar se vuelve a un formulario nuevo, no a la edición.
                if matches!(estado.modo_formulario, ModoFormulario::Editar(_)) {
                    reiniciar_formulario(estado);
                }

                estado.error = None;
                estado.modo_formulario = ModoFormulario::ConfirmarEliminacion;
            }
        }

        Message::CancelarEliminarGasto => {
            estado.error = None;
            estado.modo_formulario = ModoFormulario::Nuevo;
        }

        Message::ConfirmarEliminarCompra => {
            if let Some(compra_id) = estado
                .gasto_seleccionado
                .and_then(|id| estado.gastos.iter().find(|gasto| gasto.id == id))
                .and_then(|gasto| gasto.compra_id)
            {
                return Task::perform(
                    async move { eliminar_compra(compra_id) },
                    Message::GastoEliminado,
                );
            }
        }

        Message::ConfirmarEliminarGasto => {
            if let Some(id) = estado.gasto_seleccionado {
                return Task::perform(
                    async move {
                        eliminar_gasto(id)
                    },
                    Message::GastoEliminado,
                );
            }
        }

        Message::GastoEliminado(resultado) => {
            match resultado {
                Ok(()) => {
                    estado.error = None;
                    estado.gasto_seleccionado = None;

                    if matches!(estado.modo_formulario, ModoFormulario::ConfirmarEliminacion) {
                        estado.modo_formulario = ModoFormulario::Nuevo;
                    }

                    return Task::perform(
                        async {
                            cargar_gastos()
                        },
                        Message::GastosCargados,
                    );
                }

                Err(error) => {
                    estado.error = Some(error);
                }
            }
        }

        Message::EditarGasto => {
            if let Some(id) = estado.gasto_seleccionado
                && let Some(gasto) = estado.gastos.iter().find(|gasto| gasto.id == id).cloned()
            {
                    estado.descripcion = gasto.descripcion.clone();
                    estado.monto = monto_editable(gasto.monto);
                    estado.fecha = gasto.fecha.clone();

                    if let Err(error) = sincronizar_selectores_fecha(estado, &gasto.fecha) {
                        estado.error = Some(error);
                        return Task::none();
                    }

                    estado.categoria = estado
                        .categorias
                        .iter()
                        .find(|categoria| categoria.nombre == gasto.categoria)
                        .cloned();

                    estado.persona = estado
                        .personas
                        .iter()
                        .find(|persona| persona.nombre == gasto.persona)
                        .cloned();

                    estado.error = None;
                    estado.modo_formulario = ModoFormulario::Editar(id);
            }
        }

        Message::GastosCargados(resultado) => {
            match resultado {
                Ok(gastos) => {
                    estado.error = None;
                    estado.gastos = gastos;
                }

                Err(error) => {
                    estado.error = Some(error);
                }
            }
        }

        Message::GuardarEdicion => {
            match validar(estado) {
                Ok(monto) => {
                    estado.error = None;

                    let id = match estado.modo_formulario {
                        ModoFormulario::Editar(id) => id,
                        _ => return Task::none(),
                    };

                    let categoria = estado.categoria.clone().unwrap();
                    let persona = estado.persona.clone().unwrap();

                    let descripcion = estado.descripcion.clone();
                    let fecha = estado.fecha.clone();

                    return Task::perform(
                        async move {
                            actualizar_gasto(
                                id,
                                descripcion,
                                monto,
                                fecha,
                                categoria.id,
                                persona.id,
                            )
                        },
                        Message::GastoEditado,
                    );
                }

                Err(error) => {
                    estado.error = Some(error);
                }
            }
        }

        Message::GastoEditado(resultado) => {
            match resultado {
                Ok(()) => {
                    estado.error = None;

                    reiniciar_formulario(estado);

                    estado.gasto_seleccionado = None;
                    estado.modo_formulario = ModoFormulario::Nuevo;

                    return Task::perform(
                        async {
                            cargar_gastos()
                        },
                        Message::GastosCargados,
                    );
                }

                Err(error) => {
                    estado.error = Some(error);
                }
            }
        }

        Message::OrdenarPor(columna) => {
            if estado.columna_orden == columna {
                estado.direccion_orden = match estado.direccion_orden {
                    DireccionOrden::Ascendente => DireccionOrden::Descendente,
                    DireccionOrden::Descendente => DireccionOrden::Ascendente,
                };
            } else {
                estado.columna_orden = columna;
                estado.direccion_orden = DireccionOrden::Ascendente;
            }
        }

        Message::RecurrentesCargados(resultado) => match resultado {
            Ok(datos) => {
                let anteriores = std::mem::take(&mut estado.pendientes);
                let pendientes = if estado.pendientes_pospuestos {
                    Vec::new()
                } else {
                    crate::repository::calcular_pendientes(&datos, Local::now().date_naive())
                };

                // Conserva lo que el usuario ya marcó o editó en el aviso.
                estado.pendientes = pendientes
                    .into_iter()
                    .map(|pendiente| {
                        anteriores
                            .iter()
                            .find(|anterior| {
                                anterior.pendiente.recurrente.id == pendiente.recurrente.id
                                    && (anterior.pendiente.mes, anterior.pendiente.anio) == (pendiente.mes, pendiente.anio)
                            })
                            .cloned()
                            .unwrap_or_else(|| PendienteEditable {
                                monto: monto_editable(pendiente.recurrente.monto),
                                pendiente,
                                elegido: true,
                            })
                    })
                    .collect();
                estado.recurrentes = datos;
            }
            Err(error) => estado.error = Some(error),
        },

        Message::CargarPrevisto(id) | Message::OmitirPrevisto(id) => {
            let cargar = matches!(mensaje, Message::CargarPrevisto(_));

            if let Some(recurrente) = estado.recurrentes.recurrentes.iter().find(|recurrente| recurrente.id == id) {
                let pendiente = RecurrentePendiente {
                    recurrente: recurrente.clone(),
                    mes: estado.mes,
                    anio: estado.anio as i32,
                };
                let monto = cargar.then_some(recurrente.monto);

                return Task::perform(
                    async move { resolver_pendientes(vec![(pendiente, monto)]) },
                    Message::PendientesResueltos,
                );
            }
        }

        Message::PendienteAlternado(indice, elegido) => {
            if let Some(pendiente) = estado.pendientes.get_mut(indice) {
                pendiente.elegido = elegido;
            }
        }

        Message::PendienteMontoCambiado(indice, monto) => {
            if let Some(pendiente) = estado.pendientes.get_mut(indice) {
                pendiente.monto = monto;
            }
        }

        Message::ConfirmarPendientes => {
            let decisiones = estado
                .pendientes
                .iter()
                .map(|editable| {
                    let monto = if editable.elegido {
                        let monto = parsear_monto(&editable.monto)
                            .ok()
                            .filter(|monto| *monto > 0.0)
                            .ok_or_else(|| format!("Monto inválido en \"{}\"", editable.pendiente.recurrente.descripcion))?;
                        Some(monto)
                    } else {
                        None
                    };
                    Ok((editable.pendiente.clone(), monto))
                })
                .collect::<Result<Vec<_>, String>>();

            match decisiones {
                Ok(decisiones) => {
                    estado.error_pendientes = None;
                    return Task::perform(
                        async move { resolver_pendientes(decisiones) },
                        Message::PendientesResueltos,
                    );
                }
                Err(error) => estado.error_pendientes = Some(error),
            }
        }

        Message::PosponerPendientes => {
            estado.pendientes.clear();
            estado.error_pendientes = None;
            estado.pendientes_pospuestos = true;
        }

        Message::PendientesResueltos(resultado) => match resultado {
            Ok(()) => {
                estado.error_pendientes = None;
                return Task::batch([
                    Task::perform(async { cargar_gastos() }, Message::GastosCargados),
                    Task::perform(async { cargar_recurrentes() }, Message::RecurrentesCargados),
                ]);
            }
            Err(error) => {
                if estado.pendientes.is_empty() {
                    estado.error = Some(error);
                } else {
                    estado.error_pendientes = Some(error);
                }
            }
        },

        Message::DiaSeleccionado(dia) => {
            estado.dia = dia;
            actualizar_fecha(estado);
        }

        Message::MesFechaSeleccionado(mes) => {
            if let Some(numero) = numero_mes(&mes) {
                estado.mes_fecha = numero;
                actualizar_fecha(estado);
            }
        }

        Message::AnioSeleccionado(anio) => {
            estado.anio_fecha = anio;
            actualizar_fecha(estado);
        }
    }

    Task::none()
}

pub fn view(estado: &Estado) -> Element<'_, Message> {
    let lista = responsive(move |tamano| {
        column![barra_herramientas(estado, tamano.width), tarjeta_tabla(estado)]
            .spacing(16)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    });

    container(row![lista, panel_lateral(estado)].spacing(20).height(Length::Fill))
        .padding(24)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(estilos::FONDO)),
            ..Default::default()
        })
        .into()
}

// Bajo este ancho, la búsqueda y el filtro pasan debajo del período.
const ANCHO_BARRA_COMPACTA: f32 = 760.0;

fn barra_herramientas(estado: &Estado, ancho_disponible: f32) -> Element<'_, Message> {
    let periodo = componentes::selector_periodo(
        estado.mes,
        estado.anio as i32,
        Message::MesSeleccionado,
        Message::AnioListaSeleccionado,
        Message::PeriodoAnterior,
        Message::PeriodoSiguiente,
    );

    let buscador = container(
        row![
            iconos::icono(iconos::BUSCAR, 16.0, estilos::TEXTO_TENUE),
            text_input("Buscar gasto…", &estado.busqueda)
                .on_input(Message::BusquedaCambiada)
                .size(14)
                .padding([9, 0])
                .style(estilos::estilo_campo_sin_borde),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([0, 12])
    .style(estilos::estilo_caja_campo);

    let mut opciones = vec![TODAS_LAS_PERSONAS.to_string()];
    opciones.extend(estado.personas.iter().map(|persona| persona.nombre.clone()));

    let filtro = pick_list(
        opciones,
        Some(estado.filtro_persona.clone().unwrap_or_else(|| TODAS_LAS_PERSONAS.to_string())),
        Message::FiltroPersonaSeleccionado,
    )
    .text_size(14)
    .padding([9, 12])
    .style(estilos::estilo_selector_tarjeta)
    .menu_style(estilos::estilo_menu_selector);

    if ancho_disponible < ANCHO_BARRA_COMPACTA {
        column![
            periodo,
            row![buscador.width(Length::Fill), filtro].spacing(12).align_y(Alignment::Center),
        ]
        .spacing(12)
        .into()
    } else {
        row![periodo, Space::new().width(Length::Fill), buscador.width(Length::Fixed(240.0)), filtro]
            .spacing(12)
            .align_y(Alignment::Center)
            .into()
    }
}

/// Gastos del período que pasan la búsqueda y el filtro, ya ordenados, y cuántos tiene el período.
fn gastos_visibles(estado: &Estado) -> (Vec<&GastoDetalle>, usize) {
    let mut del_periodo: Vec<(&GastoDetalle, NaiveDate)> = estado
        .gastos
        .iter()
        .filter_map(|gasto| {
            let fecha = NaiveDate::parse_from_str(&gasto.fecha, "%d-%m-%Y").ok()?;
            (fecha.month() == estado.mes && fecha.year() as u32 == estado.anio).then_some((gasto, fecha))
        })
        .collect();

    let cantidad_periodo = del_periodo.len();
    let busqueda = estado.busqueda.trim().to_lowercase();

    del_periodo.retain(|(gasto, _)| {
        let coincide_persona = estado
            .filtro_persona
            .as_ref()
            .is_none_or(|persona| &gasto.persona == persona);

        let coincide_busqueda = busqueda.is_empty()
            || [&gasto.descripcion, &gasto.categoria, &gasto.persona]
                .iter()
                .any(|campo| campo.to_lowercase().contains(&busqueda));

        coincide_persona && coincide_busqueda
    });

    del_periodo.sort_by(|(gasto_a, fecha_a), (gasto_b, fecha_b)| {
        let orden = match estado.columna_orden {
            ColumnaOrden::Descripcion => gasto_a.descripcion.cmp(&gasto_b.descripcion),
            ColumnaOrden::Monto => gasto_a
                .monto
                .partial_cmp(&gasto_b.monto)
                .unwrap_or(std::cmp::Ordering::Equal),
            ColumnaOrden::Persona => gasto_a.persona.cmp(&gasto_b.persona),
            ColumnaOrden::Categoria => gasto_a.categoria.cmp(&gasto_b.categoria),
            ColumnaOrden::Fecha => fecha_a.cmp(fecha_b),
        };

        match estado.direccion_orden {
            DireccionOrden::Ascendente => orden,
            DireccionOrden::Descendente => orden.reverse(),
        }
    });

    (del_periodo.into_iter().map(|(gasto, _)| gasto).collect(), cantidad_periodo)
}

/// Recurrentes que todavía pueden cargarse en el período, con la búsqueda y el filtro aplicados.
fn previstos_visibles(estado: &Estado) -> Vec<&Recurrente> {
    let busqueda = estado.busqueda.trim().to_lowercase();

    let mut previstos: Vec<&Recurrente> = estado
        .recurrentes
        .previstos(estado.mes, estado.anio as i32)
        .filter(|recurrente| {
            estado.filtro_persona.as_ref().is_none_or(|persona| &recurrente.persona == persona)
                && (busqueda.is_empty()
                    || [&recurrente.descripcion, &recurrente.categoria, &recurrente.persona]
                        .iter()
                        .any(|campo| campo.to_lowercase().contains(&busqueda)))
        })
        .collect();

    previstos.sort_by_key(|recurrente| recurrente.dia);
    previstos
}

// Bajo este ancho, los metadatos pasan a una segunda línea para preservar legibilidad.
const ANCHO_TABLA_COMPACTA: f32 = 560.0;

const TODAS_LAS_PERSONAS: &str = "Todas las personas";

// Proporciones de las columnas: descripción, monto, persona, categoría y fecha.
const COLUMNAS: [u16; 5] = [26, 11, 10, 13, 10];
const ANCHO_ACCIONES: f32 = 64.0;

fn tarjeta_tabla(estado: &Estado) -> Element<'_, Message> {
    let (visibles, cantidad_periodo) = gastos_visibles(estado);
    let previstos = previstos_visibles(estado);
    let total: f64 = visibles.iter().map(|gasto| gasto.monto).sum();
    let total_previsto: f64 = previstos.iter().map(|recurrente| recurrente.monto).sum();
    let cantidad = visibles.len();

    let cuerpo: Element<'_, Message> = if visibles.is_empty() && previstos.is_empty() {
        let mensaje = if cantidad_periodo == 0 {
            format!(
                "No hay gastos en {} de {}.",
                nombre_mes(estado.mes).unwrap_or("").to_lowercase(),
                estado.anio,
            )
        } else {
            "Ningún gasto coincide con la búsqueda.".to_string()
        };

        container(text(mensaje).size(14).color(estilos::TEXTO_TENUE))
            .center(Length::Fill)
            .into()
    } else {
        responsive(move |tamano| tabla(estado, visibles.clone(), previstos.clone(), tamano.width)).into()
    };

    let resumen = if cantidad == cantidad_periodo {
        format!("{cantidad} {}", if cantidad == 1 { "gasto" } else { "gastos" })
    } else {
        format!("Mostrando {cantidad} de {cantidad_periodo} gastos")
    };

    let pie = row![
        text(format!("{resumen} · ordenados por {}", nombre_columna(estado.columna_orden)))
            .size(12)
            .color(estilos::TEXTO_TENUE),
        Space::new().width(Length::Fill),
        text(if total_previsto > 0.0 {
            format!("+ {} recurrentes opcionales", formatear_monto(total_previsto))
        } else {
            String::new()
        })
        .size(12)
        .color(estilos::TEXTO_TENUE),
        text(format!("Total {}", formatear_monto(total)))
            .size(13)
            .font(estilos::negrita())
            .color(estilos::TEXTO),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .padding([0, 16]);

    container(column![cuerpo, separador(), pie].spacing(10).height(Length::Fill))
        .padding([12, 12])
        .width(Length::Fill)
        .height(Length::Fill)
        .style(estilos::estilo_tarjeta)
        .into()
}

fn separador<'a>() -> Element<'a, Message> {
    container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(|_theme| container::Style {
            background: Some(Background::Color(estilos::BORDE)),
            ..Default::default()
        })
        .into()
}

fn tabla<'a>(
    estado: &'a Estado,
    visibles: Vec<&'a GastoDetalle>,
    previstos: Vec<&'a Recurrente>,
    ancho_disponible: f32,
) -> Element<'a, Message> {
    let compacta = ancho_disponible < ANCHO_TABLA_COMPACTA;

    let encabezado: Element<'a, Message> = if compacta {
        row![
            encabezado_columna("Descripción", ColumnaOrden::Descripcion, estado, false).width(Length::Fill),
            encabezado_columna("Monto", ColumnaOrden::Monto, estado, true).width(Length::Fixed(120.0)),
        ]
        .spacing(12)
        .into()
    } else {
        row![
            encabezado_columna("Descripción", ColumnaOrden::Descripcion, estado, false)
                .width(Length::FillPortion(COLUMNAS[0])),
            encabezado_columna("Monto", ColumnaOrden::Monto, estado, true)
                .width(Length::FillPortion(COLUMNAS[1])),
            encabezado_columna("Persona", ColumnaOrden::Persona, estado, false)
                .width(Length::FillPortion(COLUMNAS[2])),
            encabezado_columna("Categoría", ColumnaOrden::Categoria, estado, false)
                .width(Length::FillPortion(COLUMNAS[3])),
            encabezado_columna("Fecha", ColumnaOrden::Fecha, estado, false)
                .width(Length::FillPortion(COLUMNAS[4])),
            Space::new().width(Length::Fixed(ANCHO_ACCIONES)),
        ]
        .spacing(12)
        .into()
    };

    let mut filas = column![].spacing(4);

    for (indice, gasto) in visibles.into_iter().enumerate() {
        filas = filas.push(fila_gasto(estado, gasto, indice % 2 == 0, compacta));
    }

    if !previstos.is_empty() {
        filas = filas.push(
            container(
                text("RECURRENTES PREVISTOS · OPCIONALES")
                    .size(11)
                    .font(estilos::negrita())
                    .color(estilos::TEXTO_TENUE),
            )
            .padding(iced::Padding { top: 10.0, right: 16.0, bottom: 2.0, left: 16.0 }),
        );

        for recurrente in previstos {
            filas = filas.push(fila_prevista(estado, recurrente, compacta));
        }
    }

    column![
        container(encabezado).padding([4, 16]),
        separador(),
        scrollable(filas).spacing(6).height(Length::Fill),
    ]
    .spacing(8)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn encabezado_columna<'a>(
    nombre: &str,
    columna: ColumnaOrden,
    estado: &Estado,
    a_la_derecha: bool,
) -> button::Button<'a, Message> {
    let activa = estado.columna_orden == columna;

    let flecha = match (activa, estado.direccion_orden) {
        (false, _) => "",
        (true, DireccionOrden::Ascendente) => " ↑",
        (true, DireccionOrden::Descendente) => " ↓",
    };

    button(
        text(format!("{}{flecha}", nombre.to_uppercase()))
            .size(12)
            .font(estilos::negrita())
            .width(Length::Fill)
            .align_x(if a_la_derecha { Alignment::End } else { Alignment::Start }),
    )
    .padding(0)
    .on_press(Message::OrdenarPor(columna))
    .style(move |_theme, status| button::Style {
        background: None,
        text_color: if activa {
            estilos::ACENTO
        } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            estilos::TEXTO
        } else {
            estilos::TEXTO_TENUE
        },
        ..Default::default()
    })
}

fn nombre_columna(columna: ColumnaOrden) -> &'static str {
    match columna {
        ColumnaOrden::Descripcion => "descripción",
        ColumnaOrden::Monto => "monto",
        ColumnaOrden::Persona => "persona",
        ColumnaOrden::Categoria => "categoría",
        ColumnaOrden::Fecha => "fecha",
    }
}

fn celda<'a>(contenido: impl Into<Element<'a, Message>>, porcion: u16) -> Element<'a, Message> {
    container(contenido)
        .width(Length::FillPortion(porcion))
        .clip(true)
        .into()
}

fn texto_celda<'a>(contenido: impl text::IntoFragment<'a>, color: Color) -> iced::widget::Text<'a> {
    text(contenido).size(14).color(color).wrapping(Wrapping::None)
}

fn color_categoria(estado: &Estado, categoria: &str) -> Color {
    let indice = estado
        .categorias
        .iter()
        .position(|item| item.nombre == categoria)
        .unwrap_or_else(|| categoria.bytes().map(usize::from).sum());

    estilos::COLORES_CATEGORIAS[indice % estilos::COLORES_CATEGORIAS.len()]
}

fn etiqueta_categoria<'a>(estado: &Estado, categoria: &'a str, tamano: u32) -> Element<'a, Message> {
    let color = color_categoria(estado, categoria);

    row![
        container(Space::new())
            .width(Length::Fixed(8.0))
            .height(Length::Fixed(8.0))
            .style(move |_theme| container::Style {
                background: Some(Background::Color(color)),
                border: Border { radius: 4.0.into(), ..Border::default() },
                ..Default::default()
            }),
        text(categoria).size(tamano).color(estilos::TEXTO_SUAVE).wrapping(Wrapping::None),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn boton_icono<'a>(
    icono: &'static [u8],
    mensaje: Message,
    estilo: fn(&Theme, button::Status) -> button::Style,
) -> Element<'a, Message> {
    button(container(iconos::icono(icono, 14.0, estilos::TEXTO)).center(Length::Fixed(28.0)))
        .padding(0)
        .on_press(mensaje)
        .style(estilo)
        .into()
}

fn fila_gasto<'a>(estado: &'a Estado, gasto: &'a GastoDetalle, par: bool, compacta: bool) -> Element<'a, Message> {
    let seleccionado = estado.gasto_seleccionado == Some(gasto.id);
    let fecha = gasto.fecha.replace('-', "/");

    let acciones: Element<'a, Message> = if seleccionado {
        row![
            boton_icono(iconos::EDITAR, Message::EditarGasto, estilos::estilo_boton_azul),
            boton_icono(iconos::ELIMINAR, Message::SolicitarEliminarGasto, estilos::estilo_boton_peligro),
        ]
        .spacing(4)
        .into()
    } else {
        Space::new().into()
    };

    let monto = texto_celda(formatear_monto(gasto.monto), estilos::TEXTO).font(estilos::negrita());

    let contenido: Element<'a, Message> = if compacta {
        column![
            row![
                celda(texto_celda(&gasto.descripcion, estilos::TEXTO).font(estilos::negrita()), 1),
                container(monto).width(Length::Fixed(120.0)).align_right(Length::Fixed(120.0)),
            ]
            .spacing(12),
            row![
                text(format!("{fecha} · {}", gasto.persona)).size(12).color(estilos::TEXTO_TENUE),
                etiqueta_categoria(estado, &gasto.categoria, 12),
                Space::new().width(Length::Fill),
                acciones,
            ]
            .spacing(12)
            .height(Length::Fixed(28.0))
            .align_y(Alignment::Center),
        ]
        .spacing(2)
        .into()
    } else {
        row![
            celda(texto_celda(&gasto.descripcion, estilos::TEXTO).font(estilos::negrita()), COLUMNAS[0]),
            container(monto).width(Length::FillPortion(COLUMNAS[1])).align_right(Length::FillPortion(COLUMNAS[1])),
            celda(texto_celda(&gasto.persona, estilos::TEXTO_SUAVE), COLUMNAS[2]),
            celda(etiqueta_categoria(estado, &gasto.categoria, 14), COLUMNAS[3]),
            celda(texto_celda(fecha, estilos::TEXTO_TENUE), COLUMNAS[4]),
            container(acciones).width(Length::Fixed(ANCHO_ACCIONES)).align_right(Length::Fixed(ANCHO_ACCIONES)),
        ]
        .spacing(12)
        .height(Length::Fixed(28.0))
        .align_y(Alignment::Center)
        .into()
    };

    button(contenido)
        .padding([6, 16])
        .width(Length::Fill)
        .on_press(Message::GastoSeleccionado(gasto.id))
        .style(move |_theme, status| estilo_fila_gasto(seleccionado, par, status))
        .into()
}

/// Un recurrente que todavía no se cargó en el período: se muestra atenuado,
/// con botones para cargarlo u omitirlo.
fn fila_prevista<'a>(estado: &'a Estado, recurrente: &'a Recurrente, compacta: bool) -> Element<'a, Message> {
    let fecha = crate::repository::fecha_recurrente(recurrente.dia, estado.mes, estado.anio as i32)
        .map(|fecha| fecha.format("%d/%m/%Y").to_string())
        .unwrap_or_default();

    let ayuda = |boton: Element<'a, Message>, texto: &'static str| -> Element<'a, Message> {
        tooltip(
            boton,
            container(text(texto).size(12).color(estilos::TEXTO))
                .padding([4, 8])
                .style(estilos::estilo_caja_campo),
            tooltip::Position::Top,
        )
        .into()
    };

    let omitir = button(container(text("×").size(16).color(estilos::TEXTO)).center(Length::Fixed(28.0)))
        .padding(0)
        .on_press(Message::OmitirPrevisto(recurrente.id))
        .style(estilos::estilo_boton_secundario);

    let acciones = row![
        ayuda(
            boton_icono(iconos::AGREGAR, Message::CargarPrevisto(recurrente.id), estilos::estilo_boton_azul),
            "Cargar en este mes",
        ),
        ayuda(omitir.into(), "Omitir este mes"),
    ]
    .spacing(4);

    let descripcion = texto_celda(&recurrente.descripcion, estilos::TEXTO_SUAVE);
    let monto = texto_celda(formatear_monto(recurrente.monto), estilos::TEXTO_TENUE);

    let contenido: Element<'a, Message> = if compacta {
        column![
            row![
                celda(descripcion, 1),
                container(monto).width(Length::Fixed(120.0)).align_right(Length::Fixed(120.0)),
            ]
            .spacing(12),
            row![
                text(format!("{fecha} · {}", recurrente.persona)).size(12).color(estilos::TEXTO_TENUE),
                etiqueta_categoria(estado, &recurrente.categoria, 12),
                Space::new().width(Length::Fill),
                acciones,
            ]
            .spacing(12)
            .height(Length::Fixed(28.0))
            .align_y(Alignment::Center),
        ]
        .spacing(2)
        .into()
    } else {
        row![
            celda(descripcion, COLUMNAS[0]),
            container(monto).width(Length::FillPortion(COLUMNAS[1])).align_right(Length::FillPortion(COLUMNAS[1])),
            celda(texto_celda(&recurrente.persona, estilos::TEXTO_TENUE), COLUMNAS[2]),
            celda(etiqueta_categoria(estado, &recurrente.categoria, 14), COLUMNAS[3]),
            celda(texto_celda(fecha, estilos::TEXTO_TENUE), COLUMNAS[4]),
            container(acciones).width(Length::Fixed(ANCHO_ACCIONES)).align_right(Length::Fixed(ANCHO_ACCIONES)),
        ]
        .spacing(12)
        .height(Length::Fixed(28.0))
        .align_y(Alignment::Center)
        .into()
    };

    container(contenido)
        .padding([6, 16])
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: None,
            border: Border {
                color: estilos::BORDE,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn estilo_fila_gasto(seleccionado: bool, par: bool, status: button::Status) -> button::Style {
    let fondo = if seleccionado {
        estilos::BORDE
    } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        estilos::FILA_RESALTADA
    } else if par {
        estilos::TARJETA_ALTERNA
    } else {
        estilos::TARJETA
    };

    button::Style {
        background: Some(Background::Color(fondo)),
        text_color: estilos::TEXTO,
        border: Border {
            color: if seleccionado { Color { a: 0.5, ..estilos::ACENTO } } else { Color::TRANSPARENT },
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

// --------------------------------------------------
// Panel lateral
// --------------------------------------------------

fn panel_lateral(estado: &Estado) -> Element<'_, Message> {
    let contenido = match estado.modo_formulario {
        _ if !estado.pendientes.is_empty() => confirmar_pendientes(estado),
        ModoFormulario::ConfirmarEliminacion => confirmar_eliminacion(estado),
        ModoFormulario::Nuevo | ModoFormulario::Editar(_) => formulario(estado),
    };

    container(contenido)
        .width(Length::Fixed(320.0))
        .height(Length::Fill)
        .padding(20)
        .style(estilos::estilo_tarjeta)
        .into()
}

fn campo_formulario<'a>(nombre: &'a str, contenido: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    column![
        text(nombre.to_uppercase()).size(11).font(estilos::negrita()).color(estilos::TEXTO_TENUE),
        contenido.into(),
    ]
    .spacing(6)
    .into()
}

fn selector_formulario<'a, T, L, V>(
    opciones: L,
    seleccion: Option<V>,
    al_elegir: impl Fn(T) -> Message + 'a,
) -> pick_list::PickList<'a, T, L, V, Message>
where
    T: ToString + PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
{
    pick_list(opciones, seleccion, al_elegir)
        .text_size(14)
        .padding(10)
        .width(Length::Fill)
        .style(estilos::estilo_selector)
        .menu_style(estilos::estilo_menu_selector)
}

fn boton_ancho<'a>(contenido: impl Into<Element<'a, Message>>) -> button::Button<'a, Message> {
    button(container(contenido).center_x(Length::Fill))
        .width(Length::Fill)
        .padding(11)
}

fn formulario(estado: &Estado) -> Element<'_, Message> {
    let editando = matches!(estado.modo_formulario, ModoFormulario::Editar(_));
    let enviar = if editando { Message::GuardarEdicion } else { Message::Agregar };

    let anios = anios_alrededor(estado.anio_fecha as i32)
        .into_iter()
        .filter_map(|anio| u32::try_from(anio).ok())
        .collect::<Vec<_>>();

    let titulo = text(if editando { "Editar gasto" } else { "Nuevo gasto" })
        .size(18)
        .font(estilos::negrita())
        .color(estilos::TEXTO);

    let monto = container(
        row![
            text("$").size(24).color(estilos::TEXTO_TENUE),
            text_input("0", &estado.monto)
                .on_input(Message::MontoCambiado)
                .on_submit(enviar.clone())
                .size(24)
                .padding([8, 0])
                .style(estilos::estilo_campo_sin_borde),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([2, 14])
    .style(|_theme| container::Style {
        background: Some(Background::Color(estilos::CAMPO)),
        border: Border { color: estilos::ACENTO, width: 2.0, radius: 8.0.into() },
        ..Default::default()
    });

    let descripcion = text_input("Ej.: Supermercado", &estado.descripcion)
        .on_input(Message::DescripcionCambiada)
        .on_submit(enviar.clone())
        .size(14)
        .padding(10)
        .style(estilos::estilo_campo);

    let fecha = row![
        selector_formulario(DIAS, Some(estado.dia), Message::DiaSeleccionado).width(Length::Fixed(64.0)),
        selector_formulario(MESES, nombre_mes(estado.mes_fecha), |mes: &str| {
            Message::MesFechaSeleccionado(mes.to_string())
        }),
        selector_formulario(anios, Some(estado.anio_fecha), Message::AnioSeleccionado).width(Length::Fixed(84.0)),
    ]
    .spacing(8);

    let categoria = selector_formulario(
        estado.categorias.as_slice(),
        estado.categoria.as_ref(),
        Message::CategoriaSeleccionada,
    )
    .placeholder("Elegí una categoría");

    let persona = selector_formulario(
        estado.personas.as_slice(),
        estado.persona.as_ref(),
        Message::PersonaSeleccionada,
    )
    .placeholder("Elegí una persona");

    let mut contenido = column![
        titulo,
        campo_formulario("Monto", monto),
        campo_formulario("Descripción", descripcion),
        campo_formulario("Fecha", fecha),
        campo_formulario("Categoría", categoria),
        campo_formulario("Persona", persona),
    ]
    .spacing(16)
    .height(Length::Fill);

    // Las cuotas solo se eligen al cargar: al editar se modifica una cuota a la vez.
    if !editando {
        let mut fila_cuotas = row![
            selector_formulario(CUOTAS, Some(estado.cuotas), Message::CuotasSeleccionadas)
                .width(Length::Fixed(84.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        if estado.cuotas > 1 {
            fila_cuotas = fila_cuotas.push(
                container(
                    row![
                        text_input("0", &estado.interes)
                            .on_input(Message::InteresCambiado)
                            .on_submit(enviar.clone())
                            .size(14)
                            .padding([10, 0])
                            .style(estilos::estilo_campo_sin_borde),
                        text("% interés").size(13).color(estilos::TEXTO_TENUE),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([0, 10])
                .style(estilos::estilo_caja_campo),
            );
        }

        let mut campo = column![fila_cuotas].spacing(6);

        if let Some(resumen) = resumen_cuotas(estado) {
            campo = campo.push(text(resumen).size(12).color(estilos::TEXTO_SUAVE));
        }

        contenido = contenido.push(campo_formulario("Cuotas", campo));
    }

    let recientes = categorias_recientes(estado);

    if !recientes.is_empty() {
        let mut chips = row![text("Recientes:").size(12).color(estilos::TEXTO_TENUE)]
            .spacing(6)
            .align_y(Alignment::Center);

        for categoria in recientes {
            chips = chips.push(
                button(text(&categoria.nombre).size(12))
                    .padding([3, 10])
                    .on_press(Message::CategoriaSeleccionada(categoria.clone()))
                    .style(estilos::estilo_chip),
            );
        }

        contenido = contenido.push(chips.wrap().vertical_spacing(6));
    }

    if let Some(error) = &estado.error {
        contenido = contenido.push(text(error).size(13).color(estilos::TEXTO_ERROR));
    }

    let principal = if editando {
        boton_ancho(text("Guardar cambios").size(14).font(estilos::negrita()))
    } else {
        boton_ancho(
            row![
                iconos::icono(iconos::AGREGAR, 16.0, estilos::CAMPO),
                text("Agregar gasto").size(14).font(estilos::negrita()),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
    };

    contenido
        .push(Space::new().height(Length::Fill))
        .push(
            column![
                principal.on_press(enviar).style(estilos::estilo_boton_primario),
                boton_ancho(text(if editando { "Cancelar edición" } else { "Limpiar" }).size(14))
                    .padding(8)
                    .on_press(Message::Limpiar)
                    .style(estilos::estilo_boton_fantasma),
            ]
            .spacing(6),
        )
        .into()
}

fn confirmar_pendientes(estado: &Estado) -> Element<'_, Message> {
    let filas = estado.pendientes.iter().enumerate().map(|(indice, editable)| {
        let pendiente = &editable.pendiente;
        let periodo = format!(
            "{} {} · {}",
            nombre_mes(pendiente.mes).unwrap_or_default(),
            pendiente.anio,
            pendiente.recurrente.categoria
        );

        container(
            column![
                checkbox(editable.elegido)
                    .label(pendiente.recurrente.descripcion.as_str())
                    .on_toggle(move |elegido| Message::PendienteAlternado(indice, elegido))
                    .size(16)
                    .text_size(14),
                row![
                    text(periodo).size(12).color(estilos::TEXTO_TENUE).width(Length::Fill),
                    container(
                        row![
                            text("$").size(13).color(estilos::TEXTO_TENUE),
                            text_input("0", &editable.monto)
                                .on_input(move |monto| Message::PendienteMontoCambiado(indice, monto))
                                .size(13)
                                .padding([6, 0])
                                .style(estilos::estilo_campo_sin_borde),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fixed(110.0))
                    .padding([0, 8])
                    .style(estilos::estilo_caja_campo),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .spacing(6),
        )
        .padding(10)
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(estilos::CAMPO)),
            border: Border { color: estilos::BORDE, width: 1.0, radius: 8.0.into() },
            ..Default::default()
        })
        .into()
    });

    let elegidos = estado.pendientes.iter().filter(|editable| editable.elegido).count();

    let mut contenido = column![
        text("Gastos recurrentes").size(18).font(estilos::negrita()).color(estilos::TEXTO),
        text("Marcá los que querés cargar. Los que no marques se omiten y no se vuelven a proponer.")
            .size(13)
            .color(estilos::TEXTO_SUAVE),
        scrollable(column(filas).spacing(8)).height(Length::Fill),
    ]
    .spacing(14)
    .height(Length::Fill);

    if let Some(error) = &estado.error_pendientes {
        contenido = contenido.push(text(error).size(13).color(estilos::TEXTO_ERROR));
    }

    contenido
        .push(
            column![
                boton_ancho(
                    text(if elegidos == 0 { "Omitir todos".to_string() } else { format!("Cargar {elegidos} seleccionados") })
                        .size(14)
                        .font(estilos::negrita()),
                )
                .on_press(Message::ConfirmarPendientes)
                .style(estilos::estilo_boton_primario),
                boton_ancho(text("Decidir más tarde").size(14))
                    .padding(8)
                    .on_press(Message::PosponerPendientes)
                    .style(estilos::estilo_boton_fantasma),
            ]
            .spacing(6),
        )
        .into()
}

fn confirmar_eliminacion(estado: &Estado) -> Element<'_, Message> {
    let gasto = estado
        .gasto_seleccionado
        .and_then(|id| estado.gastos.iter().find(|gasto| gasto.id == id));

    let detalle: Element<'_, Message> = match gasto {
        Some(gasto) => column![
            text(&gasto.descripcion).size(14).font(estilos::negrita()).color(estilos::TEXTO),
            text(formatear_monto(gasto.monto)).size(22).font(estilos::negrita()).color(estilos::TEXTO),
            text(format!("{} · {} · {}", gasto.fecha.replace('-', "/"), gasto.persona, gasto.categoria))
                .size(12)
                .color(estilos::TEXTO_TENUE),
        ]
        .spacing(6)
        .into(),
        None => text("El gasto seleccionado").size(14).color(estilos::TEXTO).into(),
    };

    let mut contenido = column![
        text("¿Eliminar este gasto?").size(18).font(estilos::negrita()).color(estilos::TEXTO),
        container(detalle)
            .padding(14)
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(estilos::CAMPO)),
                border: Border { color: estilos::BORDE, width: 1.0, radius: 8.0.into() },
                ..Default::default()
            }),
        text("Esta acción no se puede deshacer.").size(13).color(estilos::TEXTO_SUAVE),
    ]
    .spacing(16)
    .height(Length::Fill);

    if let Some(error) = &estado.error {
        contenido = contenido.push(text(error).size(13).color(estilos::TEXTO_ERROR));
    }

    let en_cuotas = gasto.is_some_and(|gasto| gasto.compra_id.is_some());

    let mut botones = column![
        boton_ancho(
            text(if en_cuotas { "Eliminar esta cuota" } else { "Sí, eliminar" })
                .size(14)
                .font(estilos::negrita()),
        )
        .on_press(Message::ConfirmarEliminarGasto)
        .style(estilos::estilo_boton_peligro),
    ]
    .spacing(8);

    if en_cuotas {
        botones = botones.push(
            boton_ancho(text("Eliminar todas las cuotas").size(14).font(estilos::negrita()))
                .on_press(Message::ConfirmarEliminarCompra)
                .style(estilos::estilo_boton_peligro),
        );
    }

    contenido
        .push(Space::new().height(Length::Fill))
        .push(
            botones.push(
                boton_ancho(text("Cancelar").size(14))
                    .padding(10)
                    .on_press(Message::CancelarEliminarGasto)
                    .style(estilos::estilo_boton_secundario),
            ),
        )
        .into()
}

/// Hasta tres categorías distintas, de los gastos más recientes.
fn categorias_recientes(estado: &Estado) -> Vec<&Categoria> {
    let mut gastos: Vec<(&GastoDetalle, NaiveDate)> = estado
        .gastos
        .iter()
        .filter_map(|gasto| Some((gasto, NaiveDate::parse_from_str(&gasto.fecha, "%d-%m-%Y").ok()?)))
        .collect();

    gastos.sort_by(|(gasto_a, fecha_a), (gasto_b, fecha_b)| {
        fecha_b.cmp(fecha_a).then(gasto_b.id.cmp(&gasto_a.id))
    });

    let mut recientes: Vec<&Categoria> = Vec::new();

    for (gasto, _) in gastos {
        if recientes.len() == 3 {
            break;
        }

        if let Some(categoria) = estado.categorias.iter().find(|item| item.nombre == gasto.categoria)
            && !recientes.contains(&categoria)
        {
            recientes.push(categoria);
        }
    }

    recientes
}

fn validar(estado: &Estado) -> Result<f64, String> {
    if estado.fecha.trim().is_empty() {
        return Err("La fecha es obligatoria".to_string());
    }

    if NaiveDate::parse_from_str(&estado.fecha, "%d-%m-%Y").is_err() {
        return Err("La fecha debe tener el formato DD-MM-AAAA".to_string());
    }

    if estado.monto.trim().is_empty() {
        return Err("El monto es obligatorio".to_string());
    }

    let monto = parsear_monto(&estado.monto)?;

    if !monto.is_finite() || monto <= 0.0 {
        return Err("El monto debe ser mayor a 0".to_string());
    }

    if estado.descripcion.trim().is_empty() {
        return Err("La descripcion es obligatoria".to_string());
    }

    if estado.categoria.is_none() {
        return Err("Debes seleccionar una categoria".to_string());
    }

    if estado.persona.is_none() {
        return Err("Debes seleccionar una persona".to_string());
    }

    Ok(monto)
}

fn validar_interes(estado: &Estado) -> Result<f64, String> {
    if estado.cuotas <= 1 || estado.interes.trim().is_empty() {
        return Ok(0.0);
    }

    parsear_monto(&estado.interes).map_err(|_| "El interés debe ser un porcentaje válido".to_string())
}

/// "6 cuotas de $ 20.000,00 · total $ 120.000,00", si el monto ya es válido.
fn resumen_cuotas(estado: &Estado) -> Option<String> {
    if estado.cuotas <= 1 {
        return None;
    }

    let monto = parsear_monto(&estado.monto).ok().filter(|monto| *monto > 0.0)?;
    let interes = validar_interes(estado).ok()?;
    let total = crate::repository::total_con_interes(monto, interes);
    let cuota = crate::repository::repartir_cuotas(total, estado.cuotas)[0];

    Some(format!(
        "{} cuotas de {} · total {}",
        estado.cuotas,
        formatear_monto(cuota),
        formatear_monto(total)
    ))
}

pub(super) fn parsear_monto(entrada: &str) -> Result<f64, String> {
    let entrada = entrada.trim();

    // Sin coma, "1.234" se lee como miles, igual que lo muestra `formatear_monto`.
    let (entera, decimal) = if let Some(partes) = entrada.split_once(',') {
        partes
    } else if tiene_miles_validos(entrada) {
        (entrada, "")
    } else {
        entrada.split_once('.').unwrap_or((entrada, ""))
    };

    let entera_valida = son_digitos(entera) || tiene_miles_validos(entera);

    if !(entera_valida || entera.is_empty() && !decimal.is_empty())
        || !son_digitos(decimal) && !decimal.is_empty()
    {
        return Err("El monto debe ser un numero valido".to_string());
    }

    let monto: f64 = format!("0{}.{}", entera.replace('.', ""), decimal)
        .parse()
        .map_err(|_| "El monto debe ser un numero valido".to_string())?;

    Ok((monto * 100.0).round() / 100.0)
}

fn son_digitos(texto: &str) -> bool {
    !texto.is_empty() && texto.chars().all(|caracter| caracter.is_ascii_digit())
}

fn tiene_miles_validos(texto: &str) -> bool {
    let Some((primero, resto)) = texto.split_once('.') else {
        return false;
    };

    son_digitos(primero)
        && primero.len() <= 3
        && !primero.starts_with('0')
        && resto
            .split('.')
            .all(|grupo| grupo.len() == 3 && son_digitos(grupo))
}

pub(super) fn monto_editable(monto: f64) -> String {
    format!("{monto:.2}").replace('.', ",")
}

fn sincronizar_selectores_fecha(estado: &mut Estado, fecha: &str) -> Result<(), String> {
    let fecha = NaiveDate::parse_from_str(fecha, "%d-%m-%Y")
        .map_err(|_| "La fecha del gasto no es válida".to_string())?;

    estado.dia = fecha.day();
    estado.mes_fecha = fecha.month();
    estado.anio_fecha = fecha.year() as u32;

    Ok(())
}

fn actualizar_fecha(estado: &mut Estado) {
    estado.dia = estado.dia.min(ultimo_dia_del_mes(estado.mes_fecha, estado.anio_fecha));
    estado.fecha = format!(
        "{:02}-{:02}-{}",
        estado.dia,
        estado.mes_fecha,
        estado.anio_fecha
    );
}

fn ultimo_dia_del_mes(mes: u32, anio: u32) -> u32 {
    match mes {
        2 if anio.is_multiple_of(400) || (anio.is_multiple_of(4) && !anio.is_multiple_of(100)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn guardar_gasto(
    descripcion: String,
    monto: f64,
    fecha: String,
    categoria_id: i32,
    persona_id: i32,
) -> Result<(), String> {
    let conexion = crate::database::conectar_inicializada()?;

    crate::repository::agregar_gasto(
        &conexion,
        &descripcion,
        monto,
        &fecha,
        categoria_id,
        persona_id,
    )
    .map_err(|error| error.to_string())?;

    Ok(())
}

fn guardar_compra_en_cuotas(
    descripcion: String,
    total: f64,
    interes: f64,
    cuotas: u32,
    fecha: String,
    categoria_id: i32,
    persona_id: i32,
) -> Result<(), String> {
    let conexion = crate::database::conectar_inicializada()?;

    crate::repository::agregar_gasto_en_cuotas(
        &conexion,
        &descripcion,
        total,
        interes,
        cuotas,
        &fecha,
        categoria_id,
        persona_id,
    )
    .map_err(|error| error.to_string())
}

fn eliminar_compra(compra_id: i32) -> Result<(), String> {
    let conexion = crate::database::conectar_inicializada()?;

    crate::repository::eliminar_compra(&conexion, compra_id)
        .map_err(|error| error.to_string())
}

fn eliminar_gasto(id: i32) -> Result<(), String> {
    let conexion = crate::database::conectar_inicializada()?;

    crate::repository::eliminar_gasto(&conexion, id)
        .map_err(|error| error.to_string())?;

    Ok(())
}

fn actualizar_gasto(
    id: i32,
    descripcion: String,
    monto: f64,
    fecha: String,
    categoria_id: i32,
    persona_id: i32,
) -> Result<(), String> {
    let conexion = crate::database::conectar_inicializada()?;

    crate::repository::actualizar_gasto(
        &conexion,
        id,
        &descripcion,
        monto,
        &fecha,
        categoria_id,
        persona_id,
    )
    .map_err(|error| error.to_string())
}

pub fn cargar_recurrentes() -> Result<DatosRecurrentes, String> {
    let conexion = crate::database::conectar_inicializada()?;

    crate::repository::obtener_datos_recurrentes(&conexion)
        .map_err(|error| error.to_string())
}

fn resolver_pendientes(decisiones: Vec<(RecurrentePendiente, Option<f64>)>) -> Result<(), String> {
    let conexion = crate::database::conectar_inicializada()?;

    crate::repository::resolver_recurrentes(&conexion, &decisiones)
        .map_err(|error| error.to_string())
}

pub fn cargar_gastos() -> Result<Vec<GastoDetalle>, String> {
    let conexion = crate::database::conectar_inicializada()?;

    crate::repository::obtener_gastos_detalle(&conexion)
        .map_err(|error| error.to_string())
}

fn reiniciar_formulario(estado: &mut Estado) {
    let hoy = Local::now().date_naive();

    estado.fecha =
        hoy.format("%d-%m-%Y").to_string();

    estado.dia = hoy.day();
    estado.mes_fecha = hoy.month();
    estado.anio_fecha = hoy.year() as u32;

    estado.monto.clear();
    estado.descripcion.clear();
    estado.cuotas = 1;
    estado.interes.clear();

    estado.categoria =
        estado.categorias
            .iter()
            .find(|categoria| categoria.nombre == "Sin Categoria")
            .cloned();

    estado.persona =
        estado.personas
            .iter()
            .find(|persona| persona.nombre == "General")
            .cloned();
}

#[cfg(test)]
mod tests {
    use super::{
        gastos_visibles, monto_editable, parsear_monto, reiniciar_formulario, ultimo_dia_del_mes, update,
        validar, Estado, Message, ModoFormulario, TODAS_LAS_PERSONAS,
    };
    use crate::models::{Categoria, GastoDetalle, Persona};

    fn gasto(id: i32, descripcion: &str, fecha: &str, persona: &str) -> GastoDetalle {
        GastoDetalle {
            id,
            descripcion: descripcion.to_string(),
            monto: 100.0,
            fecha: fecha.to_string(),
            categoria: "Supermercado".to_string(),
            persona: persona.to_string(),
            compra_id: None,
        }
    }

    #[test]
    fn busca_y_filtra_solo_dentro_del_periodo() {
        let mut estado = Estado {
            mes: 12,
            anio: 2026,
            gastos: vec![
                gasto(1, "Verdulería", "02-12-2026", "Lucía"),
                gasto(2, "Farmacia", "05-12-2026", "Martín"),
                gasto(3, "Verdulería", "05-11-2026", "Lucía"),
            ],
            ..Estado::default()
        };

        let ids = |estado: &Estado| gastos_visibles(estado).0.iter().map(|gasto| gasto.id).collect::<Vec<_>>();
        assert_eq!(gastos_visibles(&estado).1, 2);
        assert_eq!(ids(&estado), vec![2, 1]);

        let _ = update(&mut estado, Message::BusquedaCambiada("  VERDU ".to_string()));
        assert_eq!(ids(&estado), vec![1]);

        let _ = update(&mut estado, Message::BusquedaCambiada(String::new()));
        let _ = update(&mut estado, Message::FiltroPersonaSeleccionado("Martín".to_string()));
        assert_eq!(ids(&estado), vec![2]);

        let _ = update(&mut estado, Message::FiltroPersonaSeleccionado(TODAS_LAS_PERSONAS.to_string()));
        assert_eq!(estado.filtro_persona, None);
    }

    #[test]
    fn las_flechas_cambian_el_periodo_y_descartan_la_seleccion() {
        let mut estado = Estado { mes: 1, anio: 2027, gasto_seleccionado: Some(4), ..Estado::default() };

        let _ = update(&mut estado, Message::PeriodoAnterior);
        assert_eq!((estado.mes, estado.anio, estado.gasto_seleccionado), (12, 2026, None));

        let _ = update(&mut estado, Message::PeriodoSiguiente);
        assert_eq!((estado.mes, estado.anio), (1, 2027));
    }

    #[test]
    fn acepta_montos_en_formato_local() {
        assert_eq!(parsear_monto("1.234,50"), Ok(1234.5));
        assert_eq!(parsear_monto("1234.50"), Ok(1234.5));
        assert_eq!(parsear_monto("1.234"), Ok(1234.0));
        assert_eq!(parsear_monto("1.234.567"), Ok(1234567.0));
        assert_eq!(parsear_monto("0.500"), Ok(0.5));
        assert_eq!(parsear_monto(",50"), Ok(0.5));
    }

    #[test]
    fn rechaza_montos_mal_formados() {
        for entrada in ["", ",", ".", "1,234.50", "1.23,50", "1,2,3", "1.2.3", "abc", "-5", "inf"] {
            assert!(parsear_monto(entrada).is_err(), "{entrada}");
        }
    }

    #[test]
    fn el_monto_precargado_al_editar_conserva_el_valor() {
        for monto in [0.01, 1.23, 1234.0, 1234.5, 1234567.89] {
            assert_eq!(parsear_monto(&monto_editable(monto)), Ok(monto));
        }
        assert_eq!(parsear_monto(&monto_editable(1.234)), Ok(1.23));
    }

    #[test]
    fn rechaza_montos_menores_a_un_centavo() {
        let mut estado = Estado {
            categorias: vec![Categoria { id: 1, nombre: "Sin Categoria".to_string() }],
            personas: vec![Persona { id: 1, nombre: "General".to_string() }],
            ..Estado::default()
        };
        reiniciar_formulario(&mut estado);
        estado.descripcion = "Prueba".to_string();

        estado.monto = "0,001".to_string();
        assert!(validar(&estado).is_err());

        estado.monto = "0,01".to_string();
        assert_eq!(validar(&estado), Ok(0.01));
    }

    #[test]
    fn eliminar_un_gasto_cierra_la_confirmacion() {
        let mut estado = Estado {
            gasto_seleccionado: Some(1),
            modo_formulario: ModoFormulario::ConfirmarEliminacion,
            ..Estado::default()
        };

        let _ = update(&mut estado, Message::GastoEliminado(Ok(())));

        assert!(matches!(estado.modo_formulario, ModoFormulario::Nuevo));
        assert_eq!(estado.gasto_seleccionado, None);
    }

    #[test]
    fn resume_las_cuotas_con_interes() {
        let mut estado = Estado { monto: "1.000".to_string(), cuotas: 4, ..Estado::default() };
        assert_eq!(
            super::resumen_cuotas(&estado).as_deref(),
            Some("4 cuotas de $250 · total $1.000"),
        );

        estado.interes = "20".to_string();
        assert_eq!(
            super::resumen_cuotas(&estado).as_deref(),
            Some("4 cuotas de $300 · total $1.200"),
        );

        estado.interes = "abc".to_string();
        assert!(super::validar_interes(&estado).is_err());

        estado.cuotas = 1;
        assert_eq!(super::resumen_cuotas(&estado), None);
        assert_eq!(super::validar_interes(&estado), Ok(0.0));
    }

    #[test]
    fn los_pendientes_se_confirman_con_montos_validos() {
        use crate::models::Recurrente;

        let recurrente = Recurrente {
            id: 1,
            descripcion: "Alquiler".to_string(),
            monto: 500.0,
            dia: 5,
            categoria_id: 1,
            categoria: "Sin Categoria".to_string(),
            persona_id: 1,
            persona: "General".to_string(),
            activo: true,
            ultimo_mes: 11,
            ultimo_anio: 2026,
        };
        let mut estado = Estado::default();

        let _ = update(&mut estado, Message::RecurrentesCargados(Ok(crate::models::DatosRecurrentes {
            recurrentes: vec![recurrente],
            resueltos: Vec::new(),
        })));
        assert_eq!(estado.pendientes[0].monto, "500,00");
        assert!(estado.pendientes[0].elegido);

        let _ = update(&mut estado, Message::PendienteMontoCambiado(0, "abc".to_string()));
        let _ = update(&mut estado, Message::ConfirmarPendientes);
        assert!(estado.error_pendientes.is_some());

        let _ = update(&mut estado, Message::PosponerPendientes);
        assert!(estado.pendientes.is_empty());

        // Al recargar los datos, el aviso pospuesto no vuelve a abrirse.
        let datos = estado.recurrentes.clone();
        let _ = update(&mut estado, Message::RecurrentesCargados(Ok(datos)));
        assert!(estado.pendientes.is_empty());
    }

    #[test]
    fn calcula_el_ultimo_dia_incluso_en_anios_bisiestos() {
        assert_eq!(ultimo_dia_del_mes(2, 2024), 29);
        assert_eq!(ultimo_dia_del_mes(2, 2026), 28);
        assert_eq!(ultimo_dia_del_mes(4, 2026), 30);
    }
}
