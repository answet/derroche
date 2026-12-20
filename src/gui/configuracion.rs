use chrono::{Datelike, Local};
use iced::widget::{button, column, container, pick_list, row, scrollable, text, text_input};

use iced::{Alignment, Background, Border, Element, Length, Task};

use crate::models::{Categoria, Configuracion, Persona, Recurrente};
use crate::formato::formatear_monto;
use crate::formato::{anios_alrededor, nombre_mes, numero_mes, MESES};

use std::path::{Path, PathBuf};

use crate::archivos;
use crate::estilos;
use crate::repository::{CATEGORIA_SIN_CATEGORIA_ID, PERSONA_GENERAL_ID};

#[derive(Debug, Clone)]
pub enum EliminacionPendiente {
    Categoria(Categoria),
    Persona(Persona),
    Recurrente(Recurrente),
}

/// Formulario de alta de un gasto recurrente.
pub struct NuevoRecurrente {
    pub descripcion: String,
    pub monto: String,
    pub dia: u32,
    pub categoria: Option<Categoria>,
    pub persona: Option<Persona>,
}

impl Default for NuevoRecurrente {
    fn default() -> Self {
        Self {
            descripcion: String::new(),
            monto: String::new(),
            dia: 1,
            categoria: None,
            persona: None,
        }
    }
}

pub struct Estado {
    pub mes_default: u32,
    pub anio_default: i32,

    pub categorias: Vec<Categoria>,
    pub personas: Vec<Persona>,

    pub nueva_categoria: String,
    pub nueva_persona: String,

    pub actualizacion_disponible: Option<(String, Option<String>)>,
    pub buscando_actualizacion: bool,
    pub busqueda_actualizacion_realizada: bool,
    pub error_actualizacion: Option<String>,
    pub eliminacion_pendiente: Option<EliminacionPendiente>,
    pub error: Option<String>,

    pub datos: Datos,

    pub recurrentes: Vec<Recurrente>,
    pub nuevo_recurrente: NuevoRecurrente,
    pub error_recurrentes: Option<String>,
}

/// Exportación, importación y copias de seguridad.
#[derive(Default)]
pub struct Datos {
    pub carpeta: Option<PathBuf>,
    pub archivos_csv: Vec<String>,
    pub csv_elegido: Option<String>,
    pub backups: Vec<String>,
    pub backup_elegido: Option<String>,
    /// Copia que se va a restaurar, a la espera de confirmación.
    pub restauracion_pendiente: Option<String>,
    pub trabajando: bool,
    pub resultado: Option<Result<String, String>>,
}

impl Default for Estado {
    fn default() -> Self {
        let hoy = Local::now().date_naive();

        Self {
            mes_default: hoy.month(),
            anio_default: hoy.year(),

            categorias: Vec::new(),
            personas: Vec::new(),

            nueva_categoria: String::new(),
            nueva_persona: String::new(),

            actualizacion_disponible: None,
            buscando_actualizacion: false,
            busqueda_actualizacion_realizada: false,
            error_actualizacion: None,
            eliminacion_pendiente: None,
            error: None,

            datos: Datos::default(),

            recurrentes: Vec::new(),
            nuevo_recurrente: NuevoRecurrente::default(),
            error_recurrentes: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    ConfiguracionGuardada,
    ErrorOperacion(String),
    DatosCargados(Configuracion, Vec<Categoria>, Vec<Persona>),

    MesDefaultSeleccionado(String),
    AnioDefaultSeleccionado(i32),

    GuardarConfiguracion,

    AgregarCategoria,
    SolicitarEliminarCategoria(i32),
    EliminarCategoria(i32),

    AgregarPersona,
    SolicitarEliminarPersona(i32),
    EliminarPersona(i32),
    ConfirmarEliminacion,
    CancelarEliminacion,

    CategoriaNombreCambiado(String),
    PersonaNombreCambiado(String),

    BuscarActualizacion,
    ActualizacionEncontrada(
        Result<Option<(String, Option<String>)>, String>
    ),

    #[cfg(target_os = "windows")]
    DescargarActualizacion,
    #[cfg(target_os = "windows")]
    ActualizacionDescargada(Result<std::path::PathBuf, String>),

    ListarArchivos,
    ArchivosListados(Result<(PathBuf, Vec<String>, Vec<String>), String>),
    /// `true` exporta solo el período por defecto.
    ExportarCsv(bool),
    CsvElegido(String),
    ImportarCsv,
    BackupElegido(String),
    CrearBackup,
    SolicitarRestaurar,
    RestaurarBackup(String),
    AbrirCarpeta,
    /// Resultado de exportar o crear una copia: no cambia los gastos.
    OperacionDatos(Result<String, String>),
    /// Resultado de importar o restaurar: `app::update` recarga el resto de las pantallas.
    DatosReemplazados(Result<String, String>),

    CargarRecurrentes,
    RecurrentesCargados(Result<Vec<Recurrente>, String>),
    RecurrenteDescripcionCambiada(String),
    RecurrenteMontoCambiado(String),
    RecurrenteDiaSeleccionado(u32),
    RecurrenteCategoriaSeleccionada(Categoria),
    RecurrentePersonaSeleccionada(Persona),
    AgregarRecurrente,
    AlternarRecurrente(i32, bool),
    SolicitarEliminarRecurrente(i32),
    EliminarRecurrente(i32),
    /// `app::update` vuelve a buscar pendientes cuando cambian los recurrentes.
    RecurrentesCambiados(Result<(), String>),
}

fn tarea_recurrentes(
    operacion: impl FnOnce(&rusqlite::Connection) -> rusqlite::Result<()> + Send + 'static,
) -> Task<Message> {
    Task::perform(
        async move {
            let conexion = crate::database::conectar_inicializada()?;
            operacion(&conexion).map_err(|error| error.to_string())
        },
        Message::RecurrentesCambiados,
    )
}

fn tarea_datos(
    operacion: impl FnOnce(&Path) -> Result<String, String> + Send + 'static,
    mensaje: fn(Result<String, String>) -> Message,
) -> Task<Message> {
    Task::perform(
        async move {
            let carpeta = archivos::carpeta()?;
            operacion(&carpeta)
        },
        mensaje,
    )
}

fn nombre_archivo(ruta: &Path) -> String {
    ruta.file_name().map(|nombre| nombre.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn update(estado: &mut Estado, mensaje: Message) -> Task<Message> {
    match mensaje {
        Message::ConfiguracionGuardada => {
            estado.error = None;
            Task::none()
        }

        Message::ErrorOperacion(error) => {
            estado.error = Some(error);
            Task::none()
        }

        Message::DatosCargados(configuracion, categorias, personas) => {
            estado.mes_default = configuracion.mes_default;
            estado.anio_default = configuracion.anio_default;
            estado.categorias = categorias;
            estado.personas = personas;
            estado.error = None;

            Task::batch([Task::done(Message::ListarArchivos), Task::done(Message::CargarRecurrentes)])
        }

        Message::CargarRecurrentes => Task::perform(
            async {
                let conexion = crate::database::conectar_inicializada()?;
                crate::repository::obtener_recurrentes(&conexion).map_err(|error| error.to_string())
            },
            Message::RecurrentesCargados,
        ),

        Message::RecurrentesCargados(resultado) => {
            match resultado {
                Ok(recurrentes) => estado.recurrentes = recurrentes,
                Err(error) => estado.error_recurrentes = Some(error),
            }
            Task::none()
        }

        Message::RecurrenteDescripcionCambiada(descripcion) => {
            estado.nuevo_recurrente.descripcion = descripcion;
            Task::none()
        }

        Message::RecurrenteMontoCambiado(monto) => {
            estado.nuevo_recurrente.monto = monto;
            Task::none()
        }

        Message::RecurrenteDiaSeleccionado(dia) => {
            estado.nuevo_recurrente.dia = dia;
            Task::none()
        }

        Message::RecurrenteCategoriaSeleccionada(categoria) => {
            estado.nuevo_recurrente.categoria = Some(categoria);
            Task::none()
        }

        Message::RecurrentePersonaSeleccionada(persona) => {
            estado.nuevo_recurrente.persona = Some(persona);
            Task::none()
        }

        Message::AgregarRecurrente => {
            let nuevo = &estado.nuevo_recurrente;
            let descripcion = nuevo.descripcion.trim().to_string();

            if descripcion.is_empty() {
                estado.error_recurrentes = Some("La descripción es obligatoria".to_string());
                return Task::none();
            }

            let Some(monto) = super::gastos::parsear_monto(&nuevo.monto).ok().filter(|monto| *monto > 0.0) else {
                estado.error_recurrentes = Some("El monto debe ser un número mayor a 0".to_string());
                return Task::none();
            };

            let dia = nuevo.dia;
            let categoria_id = nuevo.categoria.as_ref().map_or(CATEGORIA_SIN_CATEGORIA_ID, |categoria| categoria.id);
            let persona_id = nuevo.persona.as_ref().map_or(PERSONA_GENERAL_ID, |persona| persona.id);
            let hoy = Local::now().date_naive();

            tarea_recurrentes(move |conexion| {
                crate::repository::agregar_recurrente(
                    conexion,
                    &descripcion,
                    monto,
                    dia,
                    categoria_id,
                    persona_id,
                    (hoy.month(), hoy.year()),
                )
            })
        }

        Message::AlternarRecurrente(id, activo) => {
            let hoy = Local::now().date_naive();
            tarea_recurrentes(move |conexion| crate::repository::cambiar_activo_recurrente(conexion, id, activo, hoy))
        }

        Message::SolicitarEliminarRecurrente(id) => {
            estado.eliminacion_pendiente = estado
                .recurrentes
                .iter()
                .find(|recurrente| recurrente.id == id)
                .cloned()
                .map(EliminacionPendiente::Recurrente);
            Task::none()
        }

        Message::EliminarRecurrente(id) => {
            tarea_recurrentes(move |conexion| crate::repository::eliminar_recurrente(conexion, id))
        }

        Message::RecurrentesCambiados(resultado) => {
            match resultado {
                Ok(()) => {
                    estado.error_recurrentes = None;
                    estado.nuevo_recurrente.descripcion.clear();
                    estado.nuevo_recurrente.monto.clear();
                }
                Err(error) => estado.error_recurrentes = Some(error),
            }
            Task::done(Message::CargarRecurrentes)
        }

        Message::ListarArchivos => Task::perform(
            async {
                let carpeta = archivos::carpeta()?;
                let csv = archivos::listar(&carpeta, "csv");
                let backups = archivos::listar(&carpeta, "db");
                Ok((carpeta, csv, backups))
            },
            Message::ArchivosListados,
        ),

        Message::ArchivosListados(resultado) => {
            match resultado {
                Ok((carpeta, csv, backups)) => {
                    let datos = &mut estado.datos;
                    datos.carpeta = Some(carpeta);
                    datos.csv_elegido = datos.csv_elegido.take().filter(|nombre| csv.contains(nombre)).or_else(|| csv.first().cloned());
                    datos.backup_elegido = datos.backup_elegido.take().filter(|nombre| backups.contains(nombre)).or_else(|| backups.first().cloned());
                    datos.archivos_csv = csv;
                    datos.backups = backups;
                }
                Err(error) => estado.datos.resultado = Some(Err(error)),
            }
            Task::none()
        }

        Message::ExportarCsv(solo_periodo) => {
            let periodo = solo_periodo.then_some((estado.mes_default, estado.anio_default));
            estado.datos.trabajando = true;

            tarea_datos(
                move |carpeta| {
                    let conexion = crate::database::conectar_inicializada()?;
                    let ruta = archivos::exportar_csv(&conexion, carpeta, periodo)?;
                    Ok(format!("Gastos exportados en {}", nombre_archivo(&ruta)))
                },
                Message::OperacionDatos,
            )
        }

        Message::CsvElegido(nombre) => {
            estado.datos.csv_elegido = Some(nombre);
            Task::none()
        }

        Message::ImportarCsv => {
            let Some(nombre) = estado.datos.csv_elegido.clone() else {
                return Task::none();
            };
            estado.datos.trabajando = true;

            tarea_datos(
                move |carpeta| {
                    let conexion = crate::database::conectar_inicializada()?;
                    let resumen = archivos::importar_csv(&conexion, &carpeta.join(&nombre))?;
                    Ok(resumen.describir())
                },
                Message::DatosReemplazados,
            )
        }

        Message::BackupElegido(nombre) => {
            estado.datos.backup_elegido = Some(nombre);
            Task::none()
        }

        Message::CrearBackup => {
            estado.datos.trabajando = true;

            tarea_datos(
                |carpeta| {
                    let conexion = crate::database::conectar_inicializada()?;
                    let ruta = archivos::crear_backup(&conexion, carpeta)?;
                    Ok(format!("Copia guardada en {}", nombre_archivo(&ruta)))
                },
                Message::OperacionDatos,
            )
        }

        Message::SolicitarRestaurar => {
            estado.datos.restauracion_pendiente = estado.datos.backup_elegido.clone();
            Task::none()
        }

        Message::RestaurarBackup(nombre) => {
            estado.datos.trabajando = true;

            tarea_datos(
                move |carpeta| {
                    let respaldo = archivos::restaurar_backup(&carpeta.join(&nombre), carpeta)?;
                    Ok(format!(
                        "Copia {nombre} restaurada. Los datos anteriores quedaron en {}",
                        nombre_archivo(&respaldo)
                    ))
                },
                Message::DatosReemplazados,
            )
        }

        Message::AbrirCarpeta => {
            let resultado = archivos::carpeta().and_then(|carpeta| archivos::abrir_carpeta(&carpeta));
            if let Err(error) = resultado {
                estado.datos.resultado = Some(Err(error));
            }
            Task::none()
        }

        Message::OperacionDatos(resultado) | Message::DatosReemplazados(resultado) => {
            estado.datos.trabajando = false;
            estado.datos.resultado = Some(resultado);
            Task::done(Message::ListarArchivos)
        }

        Message::MesDefaultSeleccionado(mes) => {
            if let Some(numero) = numero_mes(&mes) {
                estado.mes_default = numero;
            }

            Task::done(Message::GuardarConfiguracion)
        }

        Message::AnioDefaultSeleccionado(anio) => {
            estado.anio_default = anio;

            Task::done(Message::GuardarConfiguracion)
        }

        // `app::update` intercepta estas operaciones porque afectan a otras pantallas.
        Message::GuardarConfiguracion
        | Message::AgregarCategoria
        | Message::AgregarPersona
        | Message::EliminarCategoria(_)
        | Message::EliminarPersona(_) => Task::none(),

        Message::SolicitarEliminarCategoria(id) => {
            estado.eliminacion_pendiente = estado
                .categorias
                .iter()
                .find(|categoria| categoria.id == id)
                .cloned()
                .map(EliminacionPendiente::Categoria);
            Task::none()
        }

        Message::SolicitarEliminarPersona(id) => {
            estado.eliminacion_pendiente = estado
                .personas
                .iter()
                .find(|persona| persona.id == id)
                .cloned()
                .map(EliminacionPendiente::Persona);
            Task::none()
        }

        Message::CancelarEliminacion => {
            estado.eliminacion_pendiente = None;
            estado.datos.restauracion_pendiente = None;
            Task::none()
        }

        Message::ConfirmarEliminacion => {
            if let Some(nombre) = estado.datos.restauracion_pendiente.take() {
                return Task::done(Message::RestaurarBackup(nombre));
            }

            let mensaje = match estado.eliminacion_pendiente.take() {
                Some(EliminacionPendiente::Categoria(categoria)) => {
                    Message::EliminarCategoria(categoria.id)
                }
                Some(EliminacionPendiente::Persona(persona)) => {
                    Message::EliminarPersona(persona.id)
                }
                Some(EliminacionPendiente::Recurrente(recurrente)) => {
                    Message::EliminarRecurrente(recurrente.id)
                }
                None => return Task::none(),
            };
            Task::done(mensaje)
        }

        Message::CategoriaNombreCambiado(nombre) => {
            estado.nueva_categoria = nombre;
            Task::none()
        }

        Message::PersonaNombreCambiado(nombre) => {
            estado.nueva_persona = nombre;
            Task::none()
        }

        Message::BuscarActualizacion => {
            estado.buscando_actualizacion = true;
            estado.busqueda_actualizacion_realizada = false;
            estado.actualizacion_disponible = None;
            estado.error_actualizacion = None;

            Task::perform(
                crate::updater::buscar_actualizacion(),
                Message::ActualizacionEncontrada,
            )
        }

        Message::ActualizacionEncontrada(resultado) => {
            estado.buscando_actualizacion = false;
            estado.busqueda_actualizacion_realizada = true;

            match resultado {
                Ok(actualizacion) => {
                    estado.actualizacion_disponible = actualizacion;
                }

                Err(error) => {
                    estado.error_actualizacion = Some(error);
                }
            }

            Task::none()
        }

        #[cfg(target_os = "windows")]
        Message::DescargarActualizacion => {
            estado.error_actualizacion = None;

            if let Some(url) = estado
                .actualizacion_disponible
                .as_ref()
                .and_then(|(_, url)| url.as_ref())
            {
                Task::perform(
                    crate::updater::descargar_actualizacion(url.clone()),
                    Message::ActualizacionDescargada,
                )
            } else {
                Task::none()
            }
        }

        #[cfg(target_os = "windows")]
        Message::ActualizacionDescargada(resultado) => {
            match resultado {
                Ok(ruta) => {
                    if let Err(error) =
                        std::process::Command::new(&ruta).spawn()
                    {
                        estado.error_actualizacion = Some(
                            format!(
                                "No se pudo ejecutar el instalador: {error}"
                            )
                        );
                    } else {
                        // El instalador necesita reemplazar el ejecutable actual.
                        // Cerrar la aplicación evita que Windows lo mantenga bloqueado.
                        return iced::exit();
                    }
                }

                Err(error) => {
                    estado.error_actualizacion = Some(error);
                }
            }

            Task::none()
        }
    }
}

pub fn view(estado: &Estado) -> Element<'_, Message> {
    let anios = anios_alrededor(estado.anio_default);

    let selector_mes = pick_list(MESES, nombre_mes(estado.mes_default), |mes| {
        Message::MesDefaultSeleccionado(mes.to_string())
    })
    .style(|_theme, _status| pick_list::Style {
        background: Background::Color(estilos::BOTON_CONFIGURACION_LISTA),
        text_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
        border: Border::default(),
        placeholder_color: estilos::BOTON_CONFIGURACION_LISTA,
        handle_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
    })
    .menu_style(estilos::estilo_menu_selector);

    let selector_anio = pick_list(
        anios,
        Some(estado.anio_default),
        Message::AnioDefaultSeleccionado,
    )
    .style(|_theme, _status| pick_list::Style {
        background: Background::Color(estilos::BOTON_CONFIGURACION_LISTA),
        text_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
        border: Border::default(),
        placeholder_color: estilos::BOTON_CONFIGURACION_LISTA,
        handle_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
    })
    .menu_style(estilos::estilo_menu_selector);

    let preferencias = container(
        column![
            text("Preferencias").size(24),
            row![text("Mes por defecto"), selector_mes,]
                .spacing(20)
                .align_y(Alignment::Center),
            row![text("Año por defecto"), selector_anio,]
                .spacing(20)
                .align_y(Alignment::Center),
        ]
        .spacing(15),
    )
    .width(Length::Fill);

    let categorias = container(
        column![
            text("Categorías").size(24),
            text_input("Nueva categoría", &estado.nueva_categoria,)
                .on_input(Message::CategoriaNombreCambiado),
            button("Agregar")
                .on_press(Message::AgregarCategoria)
                .style(estilos::estilo_boton_configuracion_agregar),
            scrollable(
                column(estado.categorias.iter().map(|categoria| {
                    let mut fila = row![text(&categoria.nombre).width(Length::Fill)]
                        .spacing(10);

                    // El registro predeterminado recibe los gastos reasignados.
                    if categoria.id != CATEGORIA_SIN_CATEGORIA_ID {
                        fila = fila.push(
                            button("Eliminar")
                                .on_press(Message::SolicitarEliminarCategoria(categoria.id))
                                .style(estilos::estilo_boton_configuracion_eliminar),
                        );
                    }

                    fila.into()
                }))
                .spacing(8),
            )
            .spacing(8)
            .height(Length::Fixed(220.0)),
        ]
        .spacing(15),
    )
    .width(Length::Fixed(250.0));

    let personas = container(
        column![
            text("Personas").size(24),
            text_input("Nueva persona", &estado.nueva_persona,)
                .on_input(Message::PersonaNombreCambiado),
            button("Agregar")
                .on_press(Message::AgregarPersona)
                .style(estilos::estilo_boton_configuracion_agregar),
            scrollable(
                column(estado.personas.iter().map(|persona| {
                    let mut fila = row![text(&persona.nombre).width(Length::Fill)]
                        .spacing(10);

                    // El registro predeterminado recibe los gastos reasignados.
                    if persona.id != PERSONA_GENERAL_ID {
                        fila = fila.push(
                            button("Eliminar")
                                .on_press(Message::SolicitarEliminarPersona(persona.id))
                                .style(estilos::estilo_boton_configuracion_eliminar),
                        );
                    }

                    fila.into()
                }))
                .spacing(8),
            )
            .spacing(8)
            .height(Length::Fixed(220.0)),
        ]
        .spacing(15),
    )
    .width(Length::Fixed(250.0));

    let contenido_actualizaciones = column![
        text("Actualizaciones").size(24),

        text(format!(
            "Versión actual: {}",
            env!("CARGO_PKG_VERSION")
        )),

        button(if estado.buscando_actualizacion {
            "Buscando..."
        } else {
            "Buscar actualizaciones"
        })
        .on_press_maybe(if estado.buscando_actualizacion {
            None
        } else {
            Some(Message::BuscarActualizacion)
        })
        .style(estilos::estilo_boton_configuracion_agregar),

        if let Some(error) = &estado.error_actualizacion {
            text(error).color(estilos::TEXTO_ERROR)
        } else if estado.busqueda_actualizacion_realizada {
            match &estado.actualizacion_disponible {
                Some((version, _)) => {
                    text(format!(
                        "Hay una nueva versión disponible: {}",
                        version
                    ))
                }

                None => {
                    text("No hay actualizaciones disponibles.")
                }
            }
        } else {
            text("")
        },
    ]
    .spacing(15);

    #[cfg(target_os = "windows")]
    let boton_descargar = button("Descargar actualización")
        .on_press(Message::DescargarActualizacion)
        .style(estilos::estilo_boton_configuracion_agregar);

    #[cfg(not(target_os = "windows"))]
    let boton_descargar = text("");

    let actualizaciones = if estado.actualizacion_disponible.is_some()
    {
        container(
            column![
                contenido_actualizaciones,
                boton_descargar,
            ]
            .spacing(15),
        )
        .width(Length::Shrink)
    } else {
        container(contenido_actualizaciones)
            .width(Length::Shrink)
    };

    let mut secciones = column![preferencias].spacing(30);

    if let Some(error) = &estado.error {
        secciones = secciones.push(text(error).color(estilos::TEXTO_ERROR));
    }

    secciones = secciones
        .push(
            container(
                row![
                    container(categorias),
                    container(personas),
                ]
                .spacing(110)
            )
            .center_x(Length::Fill),
        )
        .push(seccion_recurrentes(estado))
        .push(seccion_datos(estado))
        .push(
            container(actualizaciones)
                .width(Length::Fill)
                .align_x(Alignment::Start),
        );

    let contenido = container(scrollable(container(secciones).padding(40)).height(Length::Fill))
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(estilos::FONDO_CONFIGURACION)),
        ..Default::default()
    });

    let confirmacion = if let Some(nombre) = &estado.datos.restauracion_pendiente {
        Some((
            "¿Restaurar esta copia?".to_string(),
            nombre.clone(),
            "Los datos actuales se reemplazarán por los de la copia. Antes se guardará una copia del estado actual en la misma carpeta.".to_string(),
            "Sí, restaurar",
        ))
    } else {
        estado.eliminacion_pendiente.as_ref().map(|eliminacion| {
            let (tipo, nombre, consecuencia) = match eliminacion {
                EliminacionPendiente::Categoria(categoria) => ("categoría", &categoria.nombre, ""),
                EliminacionPendiente::Persona(persona) => ("persona", &persona.nombre, ""),
                EliminacionPendiente::Recurrente(recurrente) => (
                    "gasto recurrente",
                    &recurrente.descripcion,
                    " Los gastos ya cargados se conservan.",
                ),
            };
            let articulo = if matches!(eliminacion, EliminacionPendiente::Recurrente(_)) { "este" } else { "esta" };
            let articulo_def = if matches!(eliminacion, EliminacionPendiente::Recurrente(_)) { "el" } else { "la" };

            (
                format!("¿Eliminar {articulo} {tipo}?"),
                nombre.clone(),
                format!("Vas a eliminar {articulo_def} {tipo} \"{nombre}\".{consecuencia} Esta acción no se puede deshacer."),
                "Sí, eliminar",
            )
        })
    };

    let Some((titulo, nombre, detalle, confirmar)) = confirmacion else {
        return contenido.into();
    };

    container(
        column![
            container(
                column![
                    text(titulo).size(26),
                    text(nombre).size(20),
                    text(detalle),
                    row![
                        button("Cancelar")
                            .on_press(Message::CancelarEliminacion)
                            .style(estilos::estilo_boton_configuracion_agregar),
                        button(confirmar)
                            .on_press(Message::ConfirmarEliminacion)
                            .style(estilos::estilo_boton_configuracion_eliminar),
                    ]
                    .spacing(12),
                ]
                .spacing(16),
            )
            .padding(24)
            .width(Length::Fixed(460.0))
            .style(|_theme| container::Style {
                background: Some(Background::Color(estilos::FONDO_CONFIGURACION)),
                border: Border {
                    width: 1.0,
                    radius: 12.0.into(),
                    ..Border::default()
                },
                ..Default::default()
            }),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(estilos::FONDO_CONFIGURACION)),
        ..Default::default()
    })
    .into()
}

fn selector_archivo<'a>(
    opciones: &'a [String],
    elegido: Option<&'a String>,
    al_elegir: fn(String) -> Message,
    vacio: &'static str,
) -> Element<'a, Message> {
    pick_list(opciones, elegido, al_elegir)
        .placeholder(vacio)
        .width(Length::Fixed(320.0))
        .style(|_theme, _status| pick_list::Style {
            background: Background::Color(estilos::BOTON_CONFIGURACION_LISTA),
            text_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
            border: Border::default(),
            placeholder_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
            handle_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
        })
        .menu_style(estilos::estilo_menu_selector)
        .into()
}

const DIAS: [u32; 31] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
    11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
    21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
    31,
];

fn estilo_lista(_theme: &iced::Theme, _status: pick_list::Status) -> pick_list::Style {
    pick_list::Style {
        background: Background::Color(estilos::BOTON_CONFIGURACION_LISTA),
        text_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
        border: Border::default(),
        placeholder_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
        handle_color: estilos::BOTON_CONFIGURACION_LISTA_TEXTO,
    }
}

fn seccion_recurrentes(estado: &Estado) -> Element<'_, Message> {
    let nuevo = &estado.nuevo_recurrente;

    let categoria = nuevo
        .categoria
        .as_ref()
        .or_else(|| estado.categorias.iter().find(|categoria| categoria.id == CATEGORIA_SIN_CATEGORIA_ID));
    let persona = nuevo
        .persona
        .as_ref()
        .or_else(|| estado.personas.iter().find(|persona| persona.id == PERSONA_GENERAL_ID));

    let alta = row![
        text_input("Descripción (ej.: Alquiler)", &nuevo.descripcion)
            .on_input(Message::RecurrenteDescripcionCambiada)
            .on_submit(Message::AgregarRecurrente)
            .width(Length::Fixed(220.0)),
        text_input("Monto", &nuevo.monto)
            .on_input(Message::RecurrenteMontoCambiado)
            .on_submit(Message::AgregarRecurrente)
            .width(Length::Fixed(110.0)),
        text("Día"),
        pick_list(DIAS, Some(nuevo.dia), Message::RecurrenteDiaSeleccionado)
            .style(estilo_lista)
            .menu_style(estilos::estilo_menu_selector),
        pick_list(estado.categorias.as_slice(), categoria, Message::RecurrenteCategoriaSeleccionada)
            .style(estilo_lista)
            .menu_style(estilos::estilo_menu_selector),
        pick_list(estado.personas.as_slice(), persona, Message::RecurrentePersonaSeleccionada)
            .style(estilo_lista)
            .menu_style(estilos::estilo_menu_selector),
        button("Agregar")
            .on_press(Message::AgregarRecurrente)
            .style(estilos::estilo_boton_configuracion_agregar),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut contenido = column![
        text("Gastos recurrentes").size(24),
        text("Se proponen cada mes al abrir la aplicación; vos confirmás cuáles cargar.")
            .color(estilos::TEXTO_TENUE),
        alta,
    ]
    .spacing(15);

    if let Some(error) = &estado.error_recurrentes {
        contenido = contenido.push(text(error).color(estilos::TEXTO_ERROR));
    }

    for recurrente in &estado.recurrentes {
        let detalle = format!(
            "{} · día {} · {} · {}{}",
            formatear_monto(recurrente.monto),
            recurrente.dia,
            recurrente.categoria,
            recurrente.persona,
            if recurrente.activo { "" } else { " · en pausa" },
        );

        contenido = contenido.push(
            row![
                text(&recurrente.descripcion).width(Length::Fixed(220.0)),
                text(detalle)
                    .color(if recurrente.activo { estilos::TEXTO_SUAVE } else { estilos::TEXTO_TENUE })
                    .width(Length::Fill),
                button(if recurrente.activo { "Pausar" } else { "Reanudar" })
                    .on_press(Message::AlternarRecurrente(recurrente.id, !recurrente.activo))
                    .style(estilos::estilo_boton_configuracion_agregar),
                button("Eliminar")
                    .on_press(Message::SolicitarEliminarRecurrente(recurrente.id))
                    .style(estilos::estilo_boton_configuracion_eliminar),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }

    contenido.into()
}

fn seccion_datos(estado: &Estado) -> Element<'_, Message> {
    let datos = &estado.datos;
    let libre = |mensaje: Message| (!datos.trabajando).then_some(mensaje);
    let boton = |etiqueta: String, mensaje: Option<Message>| {
        button(text(etiqueta))
            .on_press_maybe(mensaje)
            .style(estilos::estilo_boton_configuracion_agregar)
    };

    let periodo = format!(
        "Exportar {} {}",
        nombre_mes(estado.mes_default).unwrap_or_default(),
        estado.anio_default
    );

    let carpeta = datos
        .carpeta
        .as_ref()
        .map(|carpeta| carpeta.display().to_string())
        .unwrap_or_default();

    let mut contenido = column![
        text("Datos").size(24),
        row![
            text(format!("Carpeta: {carpeta}")).color(estilos::TEXTO_TENUE),
            boton("Abrir carpeta".to_string(), Some(Message::AbrirCarpeta)),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        row![
            text("Exportar CSV").width(Length::Fixed(150.0)),
            boton(periodo, libre(Message::ExportarCsv(true))),
            boton("Exportar todo".to_string(), libre(Message::ExportarCsv(false))),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        row![
            text("Importar CSV").width(Length::Fixed(150.0)),
            selector_archivo(&datos.archivos_csv, datos.csv_elegido.as_ref(), Message::CsvElegido, "No hay archivos .csv"),
            boton(
                "Importar".to_string(),
                datos.csv_elegido.as_ref().and_then(|_| libre(Message::ImportarCsv)),
            ),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        row![
            text("Copia de seguridad").width(Length::Fixed(150.0)),
            boton("Crear copia".to_string(), libre(Message::CrearBackup)),
            selector_archivo(&datos.backups, datos.backup_elegido.as_ref(), Message::BackupElegido, "No hay copias"),
            button("Restaurar")
                .on_press_maybe(datos.backup_elegido.as_ref().and_then(|_| libre(Message::SolicitarRestaurar)))
                .style(estilos::estilo_boton_configuracion_eliminar),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    ]
    .spacing(15);

    match &datos.resultado {
        Some(Ok(mensaje)) => contenido = contenido.push(text(mensaje)),
        Some(Err(error)) => contenido = contenido.push(text(error).color(estilos::TEXTO_ERROR)),
        None => {}
    }

    contenido.into()
}
