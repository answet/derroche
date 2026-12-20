use chrono::{Datelike, Local};
use iced::widget::{button, column, container, pick_list, row, scrollable, text, text_input};

use iced::{Alignment, Background, Border, Element, Length, Task};

use crate::models::{Categoria, Configuracion, Persona, Recurrente};
use crate::formato::formatear_monto;
use crate::formato::{anios_alrededor, nombre_mes, numero_mes, MESES};

use std::path::{Path, PathBuf};

use super::iconos;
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
    pub descargando_actualizacion: bool,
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
            descargando_actualizacion: false,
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
            if estado.descargando_actualizacion {
                return Task::none();
            }

            estado.error_actualizacion = None;

            if let Some(url) = estado
                .actualizacion_disponible
                .as_ref()
                .and_then(|(_, url)| url.as_ref())
            {
                estado.descargando_actualizacion = true;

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
            estado.descargando_actualizacion = false;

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

// --------------------------------------------------
// Piezas comunes de la pantalla
// --------------------------------------------------

/// Tarjeta con título, explicación breve y contenido.
fn tarjeta<'a>(
    titulo: &'static str,
    descripcion: &'static str,
    contenido: impl Into<Element<'a, Message>>,
) -> container::Container<'a, Message> {
    container(
        column![
            column![
                text(titulo).size(18).font(estilos::negrita()).color(estilos::TEXTO),
                text(descripcion).size(13).color(estilos::TEXTO_TENUE),
            ]
            .spacing(4),
            contenido.into(),
        ]
        .spacing(16),
    )
    .padding(20)
    .width(Length::Fill)
    .style(estilos::estilo_tarjeta)
}

fn etiqueta(texto: &'static str) -> iced::widget::Text<'static> {
    text(texto.to_uppercase()).size(11).font(estilos::negrita()).color(estilos::TEXTO_TENUE)
}

fn campo<'a>(marcador: &str, valor: &'a str, al_cambiar: fn(String) -> Message, al_enviar: Message) -> iced::widget::TextInput<'a, Message> {
    text_input(marcador, valor)
        .on_input(al_cambiar)
        .on_submit(al_enviar)
        .size(14)
        .padding(9)
        .style(estilos::estilo_campo)
}

fn boton_texto<'a>(etiqueta: impl text::IntoFragment<'a>, mensaje: Option<Message>) -> button::Button<'a, Message> {
    button(text(etiqueta).size(14))
        .padding([8, 14])
        .on_press_maybe(mensaje)
        .style(estilos::estilo_boton_azul)
}

fn boton_eliminar<'a>(mensaje: Message) -> Element<'a, Message> {
    button(container(iconos::icono(iconos::ELIMINAR, 14.0, estilos::TEXTO)).center(Length::Fixed(28.0)))
        .padding(0)
        .on_press(mensaje)
        .style(estilos::estilo_boton_peligro)
        .into()
}

/// Fila de una lista con un fondo sutil, para separar los elementos.
fn fila_lista<'a>(contenido: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(contenido)
        .padding([6, 10])
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(estilos::TARJETA_ALTERNA)),
            border: Border { radius: 8.0.into(), ..Border::default() },
            ..Default::default()
        })
        .into()
}

/// Alta y listado de categorías o personas; el registro predeterminado no se puede eliminar.
#[allow(clippy::too_many_arguments)]
fn lista_nombres<'a, T>(
    elementos: &'a [T],
    nombre: impl Fn(&'a T) -> &'a str,
    id: impl Fn(&T) -> i32,
    id_predeterminado: i32,
    nuevo: &'a str,
    marcador: &'static str,
    al_cambiar: fn(String) -> Message,
    al_agregar: Message,
    al_eliminar: fn(i32) -> Message,
) -> Element<'a, Message> {
    let alta = row![
        campo(marcador, nuevo, al_cambiar, al_agregar.clone()).width(Length::Fill),
        boton_texto("Agregar", (!nuevo.trim().is_empty()).then_some(al_agregar)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let filas = column(elementos.iter().map(|elemento| {
        let mut fila = row![text(nombre(elemento)).size(14).color(estilos::TEXTO).width(Length::Fill)]
            .align_y(Alignment::Center)
            .height(Length::Fixed(28.0));

        // El registro predeterminado recibe los gastos reasignados.
        if id(elemento) == id_predeterminado {
            fila = fila.push(text("Predeterminada").size(12).color(estilos::TEXTO_TENUE));
        } else {
            fila = fila.push(boton_eliminar(al_eliminar(id(elemento))));
        }

        fila_lista(fila)
    }))
    .spacing(4);

    column![alta, scrollable(filas).spacing(6).height(Length::Fixed(200.0))]
        .spacing(12)
        .into()
}

pub fn view(estado: &Estado) -> Element<'_, Message> {
    let anios = anios_alrededor(estado.anio_default);

    let selector_mes = pick_list(MESES, nombre_mes(estado.mes_default), |mes| {
        Message::MesDefaultSeleccionado(mes.to_string())
    })
    .text_size(14)
    .padding(9)
    .width(Length::Fill)
    .style(estilos::estilo_selector)
    .menu_style(estilos::estilo_menu_selector);

    let selector_anio = pick_list(anios, Some(estado.anio_default), Message::AnioDefaultSeleccionado)
        .text_size(14)
        .padding(9)
        .width(Length::Fixed(96.0))
        .style(estilos::estilo_selector)
        .menu_style(estilos::estilo_menu_selector);

    let mut actualizacion = column![
        text(format!("Versión instalada: {}", env!("CARGO_PKG_VERSION")))
            .size(14)
            .color(estilos::TEXTO_SUAVE),
        boton_texto(
            if estado.buscando_actualizacion { "Buscando…" } else { "Buscar actualizaciones" },
            (!estado.buscando_actualizacion && !estado.descargando_actualizacion)
                .then_some(Message::BuscarActualizacion),
        ),
    ]
    .spacing(10);

    if let Some(error) = &estado.error_actualizacion {
        actualizacion = actualizacion.push(text(error).size(13).color(estilos::TEXTO_ERROR));
    } else if estado.busqueda_actualizacion_realizada {
        actualizacion = actualizacion.push(
            text(match &estado.actualizacion_disponible {
                Some((version, _)) => format!("Hay una nueva versión disponible: {version}"),
                None => "Ya tenés la última versión.".to_string(),
            })
            .size(13)
            .color(estilos::TEXTO_SUAVE),
        );
    }

    #[cfg(target_os = "windows")]
    if estado.actualizacion_disponible.is_some() {
        actualizacion = actualizacion.push(
            button(
                text(if estado.descargando_actualizacion { "Descargando…" } else { "Descargar e instalar" })
                    .size(14),
            )
            .padding([8, 14])
            .on_press_maybe((!estado.descargando_actualizacion).then_some(Message::DescargarActualizacion))
            .style(estilos::estilo_boton_primario),
        );
    }

    let general = tarjeta(
        "General",
        "Período que se abre en Gastos y Análisis.",
        column![
            column![etiqueta("Período por defecto"), row![selector_mes, selector_anio].spacing(8)].spacing(6),
            column![etiqueta("Actualizaciones"), actualizacion].spacing(6),
        ]
        .spacing(20),
    );

    let categorias = tarjeta(
        "Categorías",
        "Al eliminar una, sus gastos pasan a \"Sin Categoria\".",
        lista_nombres(
            &estado.categorias,
            |categoria: &Categoria| categoria.nombre.as_str(),
            |categoria| categoria.id,
            CATEGORIA_SIN_CATEGORIA_ID,
            &estado.nueva_categoria,
            "Nueva categoría",
            Message::CategoriaNombreCambiado,
            Message::AgregarCategoria,
            Message::SolicitarEliminarCategoria,
        ),
    );

    let personas = tarjeta(
        "Personas",
        "Al eliminar una, sus gastos pasan a \"General\".",
        lista_nombres(
            &estado.personas,
            |persona: &Persona| persona.nombre.as_str(),
            |persona| persona.id,
            PERSONA_GENERAL_ID,
            &estado.nueva_persona,
            "Nueva persona",
            Message::PersonaNombreCambiado,
            Message::AgregarPersona,
            Message::SolicitarEliminarPersona,
        ),
    );

    let mut secciones = column![
        column![
            text("Configuración").size(24).font(estilos::negrita()).color(estilos::TEXTO),
            text("Preferencias, listas y datos de la aplicación.").size(14).color(estilos::TEXTO_TENUE),
        ]
        .spacing(4),
    ]
    .spacing(20)
    .max_width(1200);

    if let Some(error) = &estado.error {
        secciones = secciones.push(text(error).size(14).color(estilos::TEXTO_ERROR));
    }

    secciones = secciones
        .push(row![general, categorias, personas].spacing(20))
        .push(seccion_recurrentes(estado))
        .push(seccion_datos(estado));

    let contenido = container(
        scrollable(container(secciones).padding(24).center_x(Length::Fill)).height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(estilos::FONDO)),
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
                    text(titulo).size(20).font(estilos::negrita()).color(estilos::TEXTO),
                    text(nombre).size(16).color(estilos::TEXTO),
                    text(detalle).size(14).color(estilos::TEXTO_SUAVE),
                    row![
                        button(text("Cancelar").size(14))
                            .padding([8, 14])
                            .on_press(Message::CancelarEliminacion)
                            .style(estilos::estilo_boton_secundario),
                        button(text(confirmar).size(14))
                            .padding([8, 14])
                            .on_press(Message::ConfirmarEliminacion)
                            .style(estilos::estilo_boton_peligro),
                    ]
                    .spacing(12),
                ]
                .spacing(16),
            )
            .padding(24)
            .width(Length::Fixed(460.0))
            .style(estilos::estilo_tarjeta),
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
        .text_size(14)
        .padding(9)
        .width(Length::Fill)
        .style(estilos::estilo_selector)
        .menu_style(estilos::estilo_menu_selector)
        .into()
}

const DIAS: [u32; 31] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
    11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
    21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
    31,
];


/// Campo con su etiqueta encima.
fn columna<'a>(nombre: &'static str, contenido: Element<'a, Message>, ancho: Length) -> Element<'a, Message> {
    column![etiqueta(nombre), contenido].spacing(6).width(ancho).into()
}

/// Grupo de acciones de la tarjeta "Datos".
fn bloque<'a>(titulo: &'static str, descripcion: &'static str, acciones: Element<'a, Message>) -> Element<'a, Message> {
    column![
        etiqueta(titulo),
        text(descripcion).size(12).color(estilos::TEXTO_TENUE),
        acciones,
    ]
    .spacing(8)
    .width(Length::Fill)
    .into()
}

fn selector_chico<'a, T, L, V>(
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
        .padding(9)
        .width(Length::Fill)
        .style(estilos::estilo_selector)
        .menu_style(estilos::estilo_menu_selector)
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
        columna(
            "Descripción",
            campo("Ej.: Alquiler", &nuevo.descripcion, Message::RecurrenteDescripcionCambiada, Message::AgregarRecurrente).into(),
            Length::FillPortion(3),
        ),
        columna(
            "Monto",
            campo("0", &nuevo.monto, Message::RecurrenteMontoCambiado, Message::AgregarRecurrente).into(),
            Length::FillPortion(2),
        ),
        columna(
            "Día",
            selector_chico(DIAS, Some(nuevo.dia), Message::RecurrenteDiaSeleccionado).into(),
            Length::Fixed(76.0),
        ),
        columna(
            "Categoría",
            selector_chico(estado.categorias.as_slice(), categoria, Message::RecurrenteCategoriaSeleccionada).into(),
            Length::FillPortion(2),
        ),
        columna(
            "Persona",
            selector_chico(estado.personas.as_slice(), persona, Message::RecurrentePersonaSeleccionada).into(),
            Length::FillPortion(2),
        ),
        boton_texto("Agregar", Some(Message::AgregarRecurrente)),
    ]
    .spacing(10)
    .align_y(Alignment::End);

    let mut contenido = column![alta].spacing(12);

    if let Some(error) = &estado.error_recurrentes {
        contenido = contenido.push(text(error).size(13).color(estilos::TEXTO_ERROR));
    }

    if estado.recurrentes.is_empty() {
        contenido = contenido.push(
            text("Todavía no hay gastos recurrentes.").size(13).color(estilos::TEXTO_TENUE),
        );
    }

    for recurrente in &estado.recurrentes {
        let color = if recurrente.activo { estilos::TEXTO } else { estilos::TEXTO_TENUE };
        let detalle = format!(
            "día {} · {} · {}{}",
            recurrente.dia,
            recurrente.categoria,
            recurrente.persona,
            if recurrente.activo { "" } else { " · en pausa" },
        );

        contenido = contenido.push(fila_lista(
            row![
                text(&recurrente.descripcion).size(14).font(estilos::negrita()).color(color).width(Length::FillPortion(3)),
                text(formatear_monto(recurrente.monto)).size(14).color(color).width(Length::FillPortion(2)),
                text(detalle).size(13).color(estilos::TEXTO_TENUE).width(Length::FillPortion(5)),
                button(
                    container(text(if recurrente.activo { "Pausar" } else { "Reanudar" }).size(13))
                        .center_x(Length::Fill),
                )
                    .width(Length::Fixed(92.0))
                    .padding([4, 12])
                    .on_press(Message::AlternarRecurrente(recurrente.id, !recurrente.activo))
                    .style(estilos::estilo_boton_secundario),
                boton_eliminar(Message::SolicitarEliminarRecurrente(recurrente.id)),
            ]
            .spacing(10)
            .height(Length::Fixed(28.0))
            .align_y(Alignment::Center),
        ));
    }

    tarjeta(
        "Gastos recurrentes",
        "Alquiler, servicios o suscripciones. Aparecen como opcionales en cada mes y al abrir la aplicación se confirman los pendientes.",
        contenido,
    )
    .into()
}

fn seccion_datos(estado: &Estado) -> Element<'_, Message> {
    let datos = &estado.datos;
    let libre = |mensaje: Message| (!datos.trabajando).then_some(mensaje);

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

    let exportar = bloque(
        "Exportar CSV",
        "Para abrir en Excel o en otra planilla.",
        row![
            boton_texto(periodo, libre(Message::ExportarCsv(true))),
            boton_texto("Todo", libre(Message::ExportarCsv(false))),
        ]
        .spacing(8)
        .into(),
    );

    let importar = bloque(
        "Importar CSV",
        "Los gastos repetidos no se duplican.",
        row![
            selector_archivo(&datos.archivos_csv, datos.csv_elegido.as_ref(), Message::CsvElegido, "No hay archivos .csv"),
            boton_texto("Importar", datos.csv_elegido.as_ref().and_then(|_| libre(Message::ImportarCsv))),
        ]
        .spacing(8)
        .into(),
    );

    let copias = bloque(
        "Copias de seguridad",
        "Restaurar guarda antes una copia del estado actual.",
        column![
            boton_texto("Crear copia ahora", libre(Message::CrearBackup)),
            row![
                selector_archivo(&datos.backups, datos.backup_elegido.as_ref(), Message::BackupElegido, "No hay copias"),
                button(text("Restaurar").size(14))
                    .padding([8, 14])
                    .on_press_maybe(datos.backup_elegido.as_ref().and_then(|_| libre(Message::SolicitarRestaurar)))
                    .style(estilos::estilo_boton_peligro),
            ]
            .spacing(8),
        ]
        .spacing(8)
        .into(),
    );

    let mut contenido = column![
        row![exportar, importar, copias].spacing(24),
        row![
            text(format!("Carpeta: {carpeta}")).size(13).color(estilos::TEXTO_TENUE).width(Length::Fill),
            button(text("Abrir carpeta").size(13))
                .padding([6, 12])
                .on_press(Message::AbrirCarpeta)
                .style(estilos::estilo_boton_secundario),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    ]
    .spacing(16);

    match &datos.resultado {
        Some(Ok(mensaje)) => contenido = contenido.push(text(mensaje).size(13).color(estilos::VERDE)),
        Some(Err(error)) => contenido = contenido.push(text(error).size(13).color(estilos::TEXTO_ERROR)),
        None => {}
    }

    tarjeta(
        "Datos",
        "Los archivos se guardan en una carpeta fija dentro de Documentos.",
        contenido,
    )
    .into()
}
