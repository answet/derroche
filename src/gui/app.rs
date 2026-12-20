use rusqlite::Connection;

use iced::widget::{button, column, row, container, svg, text};
use iced::{Element, Task, Length, Alignment, Background, Border};
use iced::border::Radius;

use super::{gastos, analisis, configuracion};

use crate::estilos;
use crate::models::{Categoria, Persona, GastoDetalle, TotalMensual, GastoPorCategoria, GastoPorPersona, Configuracion, IngresoMensual};

const ICONO: &[u8] = include_bytes!("../../assets/icono.png");
const ICONO_GASTOS: &[u8] = include_bytes!("../../assets/gastos.svg");
const ICONO_ANALISIS: &[u8] = include_bytes!("../../assets/analisis.svg");
const ICONO_CONFIGURACION: &[u8] = include_bytes!("../../assets/configuracion.svg");

pub fn run() -> iced::Result {
    let imagen = image::load_from_memory(ICONO)
        .expect("No se pudo cargar el icono")
        .into_rgba8();

    let (ancho, alto) = imagen.dimensions();

    let icono = iced::window::icon::from_rgba(imagen.into_raw(), ancho, alto)
        .expect("No se pudo cargar el icono");

    iced::application(inicializar, update, view)
        .title("Derroche")
        // La interfaz usa colores oscuros fijos: no seguir el tema del sistema.
        .theme(iced::Theme::Dark)
        .window(iced::window::Settings {
            icon: Some(icono),
            decorations: true,
            ..Default::default()
        })
        .run()
}

fn inicializar() -> (Estado, Task<Message>) {
    let estado = Estado {
        pantalla: Pantalla::Gastos,
        ..Estado::default()
    };

    let tarea = Task::perform(
        async {
            let conexion = crate::database::conectar_inicializada()?;

            let configuracion =
                crate::repository::obtener_configuracion(&conexion)
                    .map_err(|error| error.to_string())?;

            let categorias =
                crate::repository::obtener_categorias(&conexion)
                    .map_err(|error| error.to_string())?;

            let personas =
                crate::repository::obtener_personas(&conexion)
                    .map_err(|error| error.to_string())?;

            let gastos =
                crate::repository::obtener_gastos_detalle(&conexion)
                    .map_err(|error| error.to_string())?;

            Ok::<_, String>((
                configuracion,
                categorias,
                personas,
                gastos,
            ))
        },
        |resultado| match resultado {
            Ok((
                configuracion,
                categorias,
                personas,
                gastos,
            )) => {
                Message::DatosInicialesCargados(
                    configuracion,
                    categorias,
                    personas,
                    gastos,
                )
            }

            Err(error) => {
                Message::ErrorCarga(error)
            }
        },
    );

    (estado, tarea)
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Pantalla {
    #[default]
    Gastos,
    Analisis,
    Configuracion,
}

#[derive(Debug, Clone)]
pub enum Message {
    DatosInicialesCargados(
        Configuracion,
        Vec<Categoria>,
        Vec<Persona>,
        Vec<GastoDetalle>,
    ),

    CargarCategorias,
    CargarPersonas,
    CategoriasCargadas(Vec<Categoria>),
    PersonasCargadas(Vec<Persona>),
    DatosAnalisisCargados(u32, i32, f64, f64, Option<GastoDetalle>, Vec<TotalMensual>, Vec<GastoPorCategoria>, Vec<GastoPorPersona>, Vec<IngresoMensual>),

    ErrorCarga(String),
    ErrorAnalisis(u32, i32, String),
    IngresoGuardado(u32, i32, Result<(), String>),

    CategoriaAgregada,
    PersonaAgregada,
    EliminacionRealizada,

    MostrarGastos,
    MostrarAnalisis,
    MostrarConfiguracion,

    Gastos(gastos::Message),
    Analisis(analisis::Message),
    Configuracion(configuracion::Message),
}

#[derive(Default)]
struct Estado {
    pantalla: Pantalla,
    gastos: gastos::Estado,
    analisis: analisis::Estado,
    configuracion: configuracion::Estado,
}

fn conectar_db() -> Result<Connection, String> {
    crate::database::conectar_inicializada()
}

struct DatosAnalisis {
    total_mes: f64,
    total_mes_anterior: f64,
    mayor_gasto: Option<GastoDetalle>,
    totales_mensuales: Vec<TotalMensual>,
    gastos_por_categoria: Vec<GastoPorCategoria>,
    gastos_por_persona: Vec<GastoPorPersona>,
    ingresos: Vec<IngresoMensual>,
}

fn cargar_datos_analisis(
    mes: u32,
    anio: i32,
) -> Result<DatosAnalisis, String> {

    let conexion = conectar_db()?;

    let total_mes =
        crate::repository::obtener_total_mes(&conexion, mes, anio)
            .map_err(|error| error.to_string())?;

    let (mes_anterior, anio_anterior) =
        if mes == 1 {
            (12, anio - 1)
        } else {
            (mes - 1, anio)
        };

    let total_mes_anterior =
        crate::repository::obtener_total_mes(
            &conexion,
            mes_anterior,
            anio_anterior,
        )
        .map_err(|error| error.to_string())?;

    let mayor_gasto =
        crate::repository::obtener_mayor_gasto_mes(&conexion, mes, anio)
            .map_err(|error| error.to_string())?;

    let totales_mensuales =
        crate::repository::obtener_totales_mensuales(&conexion)
            .map_err(|error| error.to_string())?;

    let gastos_por_categoria =
        crate::repository::obtener_gastos_por_categoria(
            &conexion,
            mes,
            anio,
        )
        .map_err(|error| error.to_string())?;

    let gastos_por_persona =
        crate::repository::obtener_gastos_por_persona(
            &conexion,
            mes,
            anio,
        )
        .map_err(|error| error.to_string())?;

    let ingresos =
        crate::repository::obtener_ingresos(&conexion)
            .map_err(|error| error.to_string())?;

    Ok(DatosAnalisis {
        total_mes,
        total_mes_anterior,
        mayor_gasto,
        totales_mensuales,
        gastos_por_categoria,
        gastos_por_persona,
        ingresos,
    })
}

fn cargar_datos_configuracion()
    -> Result<
        (
            Configuracion,
            Vec<Categoria>,
            Vec<Persona>,
        ),
        String,
    >
{
    let conexion = conectar_db()?;

    let configuracion =
        crate::repository::obtener_configuracion(&conexion)
            .map_err(|error| error.to_string())?;

    let categorias =
        crate::repository::obtener_categorias(&conexion)
            .map_err(|error| error.to_string())?;

    let personas =
        crate::repository::obtener_personas(&conexion)
            .map_err(|error| error.to_string())?;

    Ok((
        configuracion,
        categorias,
        personas,
    ))
}

fn tarea_cargar_analisis(mes: u32, anio: i32) -> Task<Message> {
    Task::perform(
        async move { cargar_datos_analisis(mes, anio) },
        move |resultado| match resultado {
            Ok(datos) => Message::DatosAnalisisCargados(
                mes,
                anio,
                datos.total_mes,
                datos.total_mes_anterior,
                datos.mayor_gasto,
                datos.totales_mensuales,
                datos.gastos_por_categoria,
                datos.gastos_por_persona,
                datos.ingresos,
            ),

            Err(error) => Message::ErrorAnalisis(mes, anio, error),
        },
    )
}

/// Sin gastos en el mes anterior no existe un porcentaje de cambio.
fn diferencia_porcentual(total: f64, total_anterior: f64) -> Option<f64> {
    (total_anterior > 0.0).then(|| (total - total_anterior) / total_anterior * 100.0)
}

fn error_configuracion(error: String) -> Message {
    Message::Configuracion(configuracion::Message::ErrorOperacion(error))
}

fn mensaje_error_alta(error: rusqlite::Error, tipo: &str) -> String {
    if error.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) {
        format!("Ya existe una {tipo} con ese nombre")
    } else {
        error.to_string()
    }
}

fn update(estado: &mut Estado, mensaje: Message) -> Task<Message> {
    match mensaje {
        Message::MostrarGastos => {
            estado.pantalla = Pantalla::Gastos;

            estado.gastos.mes = estado.configuracion.mes_default;

            estado.gastos.anio = estado.configuracion.anio_default as u32;

            // Al restablecer el período, la selección podría quedar fuera de la vista.
            estado.gastos.gasto_seleccionado = None;

            if matches!(
                estado.gastos.modo_formulario,
                gastos::ModoFormulario::ConfirmarEliminacion
            ) {
                estado.gastos.modo_formulario = gastos::ModoFormulario::Cerrado;
            }

            Task::none()
        }

        Message::MostrarConfiguracion => {
            estado.pantalla = Pantalla::Configuracion;

            Task::perform(
                async { cargar_datos_configuracion() },
                move |resultado| match resultado {
                    Ok((configuracion, categorias, personas)) => {
                        Message::Configuracion(
                            configuracion::Message::DatosCargados(
                                configuracion,
                                categorias,
                                personas
                            )
                        )
                    }

                    Err(error) => error_configuracion(error),
                },
            )
        }

        Message::Gastos(mensaje) => {
            gastos::update(&mut estado.gastos, mensaje)
                .map(Message::Gastos)
        }

        Message::CargarCategorias => Task::perform(
            async {
                let conexion = conectar_db()?;
                crate::repository::obtener_categorias(&conexion)
                    .map_err(|error| error.to_string())
            },
            |resultado| match resultado {
                Ok(categorias) => Message::CategoriasCargadas(categorias),
                Err(error) => error_configuracion(error),
            },
        ),

        Message::CargarPersonas => Task::perform(
            async {
                let conexion = conectar_db()?;
                crate::repository::obtener_personas(&conexion)
                    .map_err(|error| error.to_string())
            },
            |resultado| match resultado {
                Ok(personas) => Message::PersonasCargadas(personas),
                Err(error) => error_configuracion(error),
            },
        ),

        Message::CategoriasCargadas(categorias) => {
            estado.gastos.categoria = estado.gastos.categoria
                .take()
                .filter(|categoria| categorias.contains(categoria));
            estado.gastos.categorias = categorias.clone();
            estado.configuracion.categorias = categorias;
            Task::none()
        }

        Message::PersonasCargadas(personas) => {
            estado.gastos.persona = estado.gastos.persona
                .take()
                .filter(|persona| personas.contains(persona));
            estado.gastos.personas = personas.clone();
            estado.configuracion.personas = personas;
            Task::none()
        }

        Message::MostrarAnalisis => {
            estado.pantalla = Pantalla::Analisis;

            estado.analisis.mes = estado.configuracion.mes_default;
            estado.analisis.anio = estado.configuracion.anio_default;
            estado.analisis.error_ingreso = None;

            tarea_cargar_analisis(estado.analisis.mes, estado.analisis.anio)
        }

        Message::Analisis(mensaje @ analisis::Message::IngresoCambiado(_)) => {
            analisis::update(&mut estado.analisis, mensaje);

            Task::none()
        }

        Message::Analisis(analisis::Message::GuardarIngreso) => {
            let ingreso = match analisis::validar_ingreso(&estado.analisis.ingreso) {
                Ok(ingreso) => ingreso,
                Err(error) => {
                    estado.analisis.error_ingreso = Some(error);
                    return Task::none();
                }
            };

            let (mes, anio) = (estado.analisis.mes, estado.analisis.anio);

            Task::perform(
                async move {
                    let conexion = conectar_db()?;

                    match ingreso {
                        Some(monto) => crate::repository::guardar_ingreso(&conexion, mes, anio, monto),
                        None => crate::repository::eliminar_ingreso(&conexion, mes, anio),
                    }
                    .map_err(|error| error.to_string())
                },
                move |resultado| Message::IngresoGuardado(mes, anio, resultado),
            )
        }

        Message::IngresoGuardado(mes, anio, resultado) => {
            match resultado {
                Ok(()) => tarea_cargar_analisis(estado.analisis.mes, estado.analisis.anio),

                Err(error) => {
                    if estado.analisis.mes == mes && estado.analisis.anio == anio {
                        estado.analisis.error_ingreso = Some(error);
                    }

                    Task::none()
                }
            }
        }

        Message::Analisis(mensaje) => {
            // El resto de los mensajes de esta pantalla cambia el período.
            analisis::update(
                &mut estado.analisis,
                mensaje,
            );

            tarea_cargar_analisis(estado.analisis.mes, estado.analisis.anio)
        }

        Message::DatosAnalisisCargados(
            mes,
            anio,
            total,
            total_anterior,
            mayor_gasto,
            totales,
            gastos_por_categoria,
            gastos_por_persona,
            ingresos,
        ) => {
            if estado.analisis.mes != mes || estado.analisis.anio != anio {
                return Task::none();
            }

            estado.analisis.total_mes = total;
            estado.analisis.total_mes_anterior = total_anterior;
            estado.analisis.mayor_gasto = mayor_gasto;
            estado.analisis.totales_mensuales = totales;
            estado.analisis.gastos_por_categoria = gastos_por_categoria;
            estado.analisis.gastos_por_persona = gastos_por_persona;
            estado.analisis.cargar_ingresos(ingresos);

            estado.analisis.diferencia_mes = diferencia_porcentual(total, total_anterior);
            estado.analisis.error = None;

            Task::none()
        }

        Message::ErrorAnalisis(mes, anio, error) => {
            if estado.analisis.mes == mes && estado.analisis.anio == anio {
                estado.analisis.error = Some(error);
            }

            Task::none()
        }

        Message::ErrorCarga(error) => {
            estado.gastos.error = Some(error.clone());
            estado.configuracion.error = Some(error);

            Task::none()
        }

        Message::CategoriaAgregada => {
            estado.configuracion.nueva_categoria.clear();
            estado.configuracion.error = None;

            Task::done(Message::CargarCategorias)
        }

        Message::PersonaAgregada => {
            estado.configuracion.nueva_persona.clear();
            estado.configuracion.error = None;

            Task::done(Message::CargarPersonas)
        }

        // Los gastos se reasignan en la base, por lo que también hay que recargarlos.
        Message::EliminacionRealizada => {
            estado.configuracion.error = None;

            Task::batch([
                Task::done(Message::CargarCategorias),
                Task::done(Message::CargarPersonas),
                Task::perform(
                    async { gastos::cargar_gastos() },
                    |resultado| Message::Gastos(gastos::Message::GastosCargados(resultado)),
                ),
            ])
        }

        Message::Configuracion(mensaje) => {
            match mensaje {
                configuracion::Message::GuardarConfiguracion => {
                    let mes = estado.configuracion.mes_default;
                    let anio = estado.configuracion.anio_default;

                    Task::perform(
                        async move {
                            let conexion = conectar_db()?;

                            crate::repository::actualizar_configuracion(
                                &conexion,
                                mes,
                                anio,
                            )
                            .map_err(|error| error.to_string())?;

                            Ok::<(), String>(())
                        },
                        |resultado| match resultado {
                            Ok(()) => Message::Configuracion(
                                configuracion::Message::ConfiguracionGuardada
                            ),
                            Err(error) => error_configuracion(error),
                        },
                    )
                }

                configuracion::Message::AgregarCategoria => {
                    let nombre =
                        estado.configuracion.nueva_categoria
                            .trim()
                            .to_string();

                    if nombre.is_empty() {
                        return Task::none();
                    }

                    Task::perform(
                        async move {
                            let conexion = conectar_db()?;

                            crate::repository::agregar_categoria(
                                &conexion,
                                &nombre,
                            )
                            .map_err(|error| mensaje_error_alta(error, "categoría"))?;

                            Ok::<(), String>(())
                        },
                        |resultado| match resultado {
                            Ok(()) => Message::CategoriaAgregada,
                            Err(error) => error_configuracion(error),
                        },
                    )
                }

                configuracion::Message::AgregarPersona => {
                    let nombre =
                        estado.configuracion.nueva_persona
                            .trim()
                            .to_string();

                    if nombre.is_empty() {
                        return Task::none();
                    }

                    Task::perform(
                        async move {
                            let conexion = conectar_db()?;

                            crate::repository::agregar_persona(
                                &conexion,
                                &nombre,
                            )
                            .map_err(|error| mensaje_error_alta(error, "persona"))?;

                            Ok::<(), String>(())
                        },
                        |resultado| match resultado {
                            Ok(()) => Message::PersonaAgregada,
                            Err(error) => error_configuracion(error),
                        },
                    )
                }

                configuracion::Message::EliminarCategoria(id) => {
                    Task::perform(
                        async move {
                            let conexion = conectar_db()?;

                            crate::repository::eliminar_categoria(
                                &conexion,
                                id,
                            )
                            .map_err(|error| error.to_string())?;

                            Ok::<(), String>(())
                        },
                        |resultado| match resultado {
                            Ok(()) => Message::EliminacionRealizada,
                            Err(error) => error_configuracion(error),
                        },
                    )
                }

                configuracion::Message::EliminarPersona(id) => {
                    Task::perform(
                        async move {
                            let conexion = conectar_db()?;

                            crate::repository::eliminar_persona(
                                &conexion,
                                id,
                            )
                            .map_err(|error| error.to_string())?;

                            Ok::<(), String>(())
                        },
                        |resultado| match resultado {
                            Ok(()) => Message::EliminacionRealizada,
                            Err(error) => error_configuracion(error),
                        },
                    )
                }

                mensaje => {
                    configuracion::update(
                        &mut estado.configuracion,
                        mensaje,
                    )
                    .map(Message::Configuracion)
                }
            }
        }

        Message::DatosInicialesCargados(
            configuracion,
            categorias,
            personas,
            gastos,
        ) => {
            estado.configuracion.mes_default = configuracion.mes_default;
            estado.configuracion.anio_default = configuracion.anio_default;
            estado.configuracion.categorias = categorias.clone();
            estado.configuracion.personas = personas.clone();
            estado.gastos.mes = configuracion.mes_default;
            estado.gastos.anio = configuracion.anio_default as u32;
            estado.gastos.categorias = categorias;
            estado.gastos.personas = personas;
            estado.gastos.gastos = gastos;
            estado.analisis.mes = configuracion.mes_default;
            estado.analisis.anio = configuracion.anio_default;

            Task::none()
        }
    }
}

fn view(estado: &Estado) -> Element<'_, Message> {
    let contenido = match estado.pantalla {
        Pantalla::Gastos => gastos::view(&estado.gastos).map(Message::Gastos),
        Pantalla::Analisis => analisis::view(&estado.analisis).map(Message::Analisis),
        Pantalla::Configuracion => configuracion::view(&estado.configuracion).map(Message::Configuracion),
    };

    column![
        barra_navegacion(estado),

        container(contenido)
            .width(Length::Fill)
            .height(Length::Fill)
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn barra_navegacion(estado: &Estado) -> Element<'static, Message> {
    let color_gastos = if estado.pantalla == Pantalla::Gastos {
        estilos::FONDO_GASTOS
    } else {
        estilos::BOTONES_BARRA_SUPERIOR_INACTIVOS
    };

    let color_analisis = if estado.pantalla == Pantalla::Analisis {
        estilos::FONDO_ANALISIS
    } else {
        estilos::BOTONES_BARRA_SUPERIOR_INACTIVOS
    };

    let color_configuracion = if estado.pantalla == Pantalla::Configuracion {
        estilos::FONDO_CONFIGURACION
    } else {
        estilos::BOTONES_BARRA_SUPERIOR_INACTIVOS
    };

    container(
        row![
            container(
                button(
                        row![
                            svg(svg::Handle::from_memory(ICONO_GASTOS))
                                .width(20)
                                .height(20)
                                .style(|_theme, _status| svg::Style {
                                    color: Some(estilos::TEXTO_BARRA_SUPERIOR),
                                }),

                            text("Gastos"),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center)
                    )
                    .on_press(Message::MostrarGastos)
                    .style(|_theme, _status| button::Style {
                        background: None,
                        text_color: estilos::TEXTO_BARRA_SUPERIOR,
                        border: Border::default(),
                        ..Default::default()
                    })
            )
            .padding([8, 16])
            .style(move |_theme| container::Style {
                background: Some(Background::Color(color_gastos)),
                border: Border {
                    color: color_gastos,
                    width: 0.0,
                    radius: Radius {
                        top_left: 14.0,
                        top_right: 14.0,
                        bottom_right: 0.0,
                        bottom_left: 0.0,
                    },
                },
                ..Default::default()
            }),

            container(
                button(
                        row![
                            svg(svg::Handle::from_memory(ICONO_ANALISIS))
                                .width(20)
                                .height(20)
                                .style(|_theme, _status| svg::Style {
                                    color: Some(estilos::TEXTO_BARRA_SUPERIOR),
                                }),

                            text("Analisis"),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center)
                    )
                    .on_press(Message::MostrarAnalisis)
                    .style(|_theme, _status| button::Style {
                        background: None,
                        text_color: estilos::TEXTO_BARRA_SUPERIOR,
                        border: Border::default(),
                        ..Default::default()
                    })
            )
            .padding([8, 16])
            .style(move |_theme| container::Style {
                background: Some(Background::Color(color_analisis)),
                border: Border {
                    color: color_analisis,
                    width: 0.0,
                    radius: Radius {
                        top_left: 14.0,
                        top_right: 14.0,
                        bottom_right: 0.0,
                        bottom_left: 0.0,
                    },
                },
                ..Default::default()
            }),

            container(
                button(
                        row![
                            svg(svg::Handle::from_memory(ICONO_CONFIGURACION))
                                .width(20)
                                .height(20)
                                .style(|_theme, _status| svg::Style {
                                    color: Some(estilos::TEXTO_BARRA_SUPERIOR),
                                }),

                            text("Configuracion"),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center)
                    )
                    .on_press(Message::MostrarConfiguracion)
                    .style(|_theme, _status| button::Style {
                        background: None,
                        text_color: estilos::TEXTO_BARRA_SUPERIOR,
                        border: Border::default(),
                        ..Default::default()
                    })
            )
            .padding([8, 16])
            .style(move |_theme| container::Style {
                background: Some(Background::Color(color_configuracion)),
                border: Border {
                    color: color_configuracion,
                    width: 0.0,
                    radius: Radius {
                        top_left: 14.0,
                        top_right: 14.0,
                        bottom_right: 0.0,
                        bottom_left: 0.0,
                    },
                },
                ..Default::default()
            }),
        ]
        .spacing(10)
        .align_y(Alignment::End),
    )
    .width(Length::Fill)
    .height(Length::Shrink)
    .padding(iced::Padding {
        top: 10.0,
        right: 10.0,
        bottom: 0.0,
        left: 10.0,
    })
    .style(|_theme| container::Style {
        background: Some(Background::Color(estilos::FONDO_BARRA_SUPERIOR)),
        border: Border::default(),
        ..Default::default()
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::{configuracion, diferencia_porcentual, gastos, update, Estado, Message};
    use crate::models::Categoria;

    #[test]
    fn no_hay_diferencia_sin_gastos_en_el_mes_anterior() {
        assert_eq!(diferencia_porcentual(100.0, 0.0), None);
        assert_eq!(diferencia_porcentual(150.0, 100.0), Some(50.0));
    }

    #[test]
    fn el_campo_solo_se_vacia_si_el_alta_tuvo_exito() {
        let mut estado = Estado::default();
        estado.configuracion.nueva_categoria = "Comida".to_string();

        let _ = update(&mut estado, Message::Configuracion(
            configuracion::Message::ErrorOperacion("duplicada".to_string()),
        ));
        assert_eq!(estado.configuracion.nueva_categoria, "Comida");
        assert_eq!(estado.configuracion.error.as_deref(), Some("duplicada"));

        let _ = update(&mut estado, Message::CategoriaAgregada);
        assert!(estado.configuracion.nueva_categoria.is_empty());
        assert_eq!(estado.configuracion.error, None);
    }

    #[test]
    fn descarta_del_formulario_una_categoria_eliminada() {
        let mut estado = Estado::default();
        estado.gastos.categoria = Some(Categoria { id: 2, nombre: "Comida".to_string() });

        let _ = update(&mut estado, Message::CategoriasCargadas(vec![
            Categoria { id: 1, nombre: "Sin Categoria".to_string() },
        ]));

        assert_eq!(estado.gastos.categoria, None);
    }

    #[test]
    fn volver_a_gastos_descarta_la_seleccion() {
        let mut estado = Estado::default();
        estado.gastos.gasto_seleccionado = Some(1);
        estado.gastos.modo_formulario = gastos::ModoFormulario::ConfirmarEliminacion;

        let _ = update(&mut estado, Message::MostrarGastos);

        assert_eq!(estado.gastos.gasto_seleccionado, None);
        assert!(matches!(estado.gastos.modo_formulario, gastos::ModoFormulario::Cerrado));
    }
}
