use rusqlite::Connection;

use iced::widget::{button, column, row, container, text};
use iced::{Element, Task, Length, Alignment, Background, Border, Color};

use super::{gastos, analisis, configuracion, iconos};

use crate::estilos;
use crate::models::{Categoria, Persona, GastoDetalle, TotalMensual, GastoPorCategoria, GastoPorPersona, Configuracion, IngresoMensual};

const ICONO: &[u8] = include_bytes!("../../assets/icono.png");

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
            size: iced::Size::new(1280.0, 820.0),
            min_size: Some(iced::Size::new(960.0, 640.0)),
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
                estado.gastos.modo_formulario = gastos::ModoFormulario::Nuevo;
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
            estado.gastos.completar_seleccion();
            estado.configuracion.nuevo_recurrente.categoria = estado.configuracion.nuevo_recurrente.categoria
                .take()
                .filter(|categoria| categorias.contains(categoria));
            estado.configuracion.categorias = categorias;
            Task::none()
        }

        Message::PersonasCargadas(personas) => {
            estado.gastos.persona = estado.gastos.persona
                .take()
                .filter(|persona| personas.contains(persona));
            estado.gastos.personas = personas.clone();
            estado.gastos.completar_seleccion();
            // Una persona eliminada ya no tiene gastos que filtrar.
            if estado.gastos.filtro_persona.as_ref()
                .is_some_and(|nombre| !personas.iter().any(|persona| &persona.nombre == nombre))
            {
                estado.gastos.filtro_persona = None;
            }
            estado.configuracion.nuevo_recurrente.persona = estado.configuracion.nuevo_recurrente.persona
                .take()
                .filter(|persona| personas.contains(persona));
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
                Task::done(Message::Configuracion(configuracion::Message::CargarRecurrentes)),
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

                mensaje @ configuracion::Message::RecurrentesCambiados(_) => {
                    let exito = matches!(&mensaje, configuracion::Message::RecurrentesCambiados(Ok(())));
                    let tarea = configuracion::update(&mut estado.configuracion, mensaje).map(Message::Configuracion);

                    if exito { Task::batch([tarea, tarea_cargar_pendientes()]) } else { tarea }
                }

                // Importar o restaurar cambia gastos, categorías, personas y preferencias.
                mensaje @ configuracion::Message::DatosReemplazados(_) => {
                    let exito = matches!(&mensaje, configuracion::Message::DatosReemplazados(Ok(_)));
                    let tarea = configuracion::update(&mut estado.configuracion, mensaje).map(Message::Configuracion);

                    if !exito {
                        return tarea;
                    }

                    Task::batch([
                        tarea,
                        Task::done(Message::MostrarConfiguracion),
                        tarea_cargar_pendientes(),
                        Task::done(Message::CargarCategorias),
                        Task::done(Message::CargarPersonas),
                        Task::perform(
                            async { gastos::cargar_gastos() },
                            |resultado| Message::Gastos(gastos::Message::GastosCargados(resultado)),
                        ),
                    ])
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
            estado.gastos.completar_seleccion();
            estado.gastos.gastos = gastos;
            estado.analisis.mes = configuracion.mes_default;
            estado.analisis.anio = configuracion.anio_default;

            tarea_cargar_pendientes()
        }
    }
}

fn tarea_cargar_pendientes() -> Task<Message> {
    Task::perform(
        async { gastos::cargar_recurrentes() },
        |resultado| Message::Gastos(gastos::Message::RecurrentesCargados(resultado)),
    )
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
    let pestana = |icono: &'static [u8], etiqueta: &'static str, pantalla: Pantalla, mensaje: Message| {
        let activa = estado.pantalla == pantalla;

        button(
            row![
                iconos::icono(icono, 16.0, if activa { estilos::TEXTO } else { estilos::TEXTO_SUAVE }),
                text(etiqueta).size(14).font(estilos::negrita()),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 16])
        .on_press(mensaje)
        .style(move |_theme, status| {
            let fondo = if activa {
                estilos::BORDE
            } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                estilos::FONDO
            } else {
                estilos::TARJETA
            };

            button::Style {
                background: Some(Background::Color(fondo)),
                text_color: if activa { estilos::TEXTO } else { estilos::TEXTO_SUAVE },
                border: Border {
                    color: if activa { Color { a: 0.4, ..estilos::ACENTO } } else { Color::TRANSPARENT },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..Default::default()
            }
        })
    };

    let marca = row![
        container(iconos::icono(iconos::BILLETERA, 16.0, estilos::CAMPO))
            .center(Length::Fixed(32.0))
            .style(|_theme| container::Style {
                background: Some(Background::Color(estilos::ACENTO)),
                border: Border { radius: 8.0.into(), ..Border::default() },
                ..Default::default()
            }),
        text("Derroche").size(18).font(estilos::negrita()).color(estilos::TEXTO),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let pestanas = row![
        pestana(iconos::GASTOS, "Gastos", Pantalla::Gastos, Message::MostrarGastos),
        pestana(iconos::ANALISIS, "Análisis", Pantalla::Analisis, Message::MostrarAnalisis),
        pestana(iconos::CONFIGURACION, "Configuración", Pantalla::Configuracion, Message::MostrarConfiguracion),
    ]
    .spacing(8);

    let datos_locales = row![
        iconos::icono(iconos::DISCO, 14.0, estilos::TEXTO_TENUE),
        text("Datos locales").size(12).color(estilos::TEXTO_TENUE),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    // Los extremos ocupan lo mismo para que las pestañas queden centradas.
    container(
        row![
            container(marca).width(Length::Fill),
            pestanas,
            container(datos_locales).width(Length::Fill).align_right(Length::Fill),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(56.0))
    .padding([0, 24])
    .center_y(Length::Fixed(56.0))
    .style(|_theme| container::Style {
        background: Some(Background::Color(estilos::FONDO_BARRA_SUPERIOR)),
        border: Border { color: estilos::TARJETA, width: 1.0, radius: 0.0.into() },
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

        // La categoría eliminada se reemplaza por la inicial.
        assert_eq!(estado.gastos.categoria, Some(Categoria { id: 1, nombre: "Sin Categoria".to_string() }));
    }

    #[test]
    fn volver_a_gastos_descarta_la_seleccion() {
        let mut estado = Estado::default();
        estado.gastos.gasto_seleccionado = Some(1);
        estado.gastos.modo_formulario = gastos::ModoFormulario::ConfirmarEliminacion;

        let _ = update(&mut estado, Message::MostrarGastos);

        assert_eq!(estado.gastos.gasto_seleccionado, None);
        assert!(matches!(estado.gastos.modo_formulario, gastos::ModoFormulario::Nuevo));
    }
}
