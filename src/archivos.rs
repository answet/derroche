//! Exportación e importación de gastos en CSV y copias de seguridad de la base.
//!
//! Todo se guarda en una carpeta fija: `Documentos/Derroche` (o el directorio de datos
//! de la aplicación si el sistema no tiene carpeta de documentos).

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};
use rusqlite::Connection;

const SEPARADOR: char = ';';
const ENCABEZADO: &str = "fecha;descripcion;monto;categoria;persona";
const BOM: &str = "\u{feff}";

pub fn carpeta() -> Result<PathBuf, String> {
    let carpeta = directories::UserDirs::new()
        .and_then(|dirs| dirs.document_dir().map(|documentos| documentos.join("Derroche")))
        .or_else(|| {
            directories::ProjectDirs::from("", "", "Derroche")
                .map(|dirs| dirs.data_local_dir().join("archivos"))
        })
        .ok_or_else(|| "No se pudo determinar la carpeta de archivos".to_string())?;

    std::fs::create_dir_all(&carpeta)
        .map_err(|error| format!("No se pudo crear la carpeta {}: {error}", carpeta.display()))?;

    Ok(carpeta)
}

/// Nombres de los archivos de la carpeta con esa extensión, del más reciente al más antiguo.
pub fn listar(carpeta: &Path, extension: &str) -> Vec<String> {
    let Ok(entradas) = std::fs::read_dir(carpeta) else {
        return Vec::new();
    };

    let mut archivos: Vec<(std::time::SystemTime, String)> = entradas
        .filter_map(Result::ok)
        .filter(|entrada| entrada.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case(extension)))
        .filter_map(|entrada| {
            let modificado = entrada.metadata().and_then(|datos| datos.modified()).ok()?;
            Some((modificado, entrada.file_name().into_string().ok()?))
        })
        .collect();

    archivos.sort_by(|a, b| b.cmp(a));
    archivos.into_iter().map(|(_, nombre)| nombre).collect()
}

pub fn abrir_carpeta(carpeta: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let programa = "explorer";
    #[cfg(target_os = "macos")]
    let programa = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let programa = "xdg-open";

    std::process::Command::new(programa)
        .arg(carpeta)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("No se pudo abrir la carpeta: {error}"))
}

// --------------------------------------------------
// CSV
// --------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct FilaCsv {
    pub fecha: String,
    pub descripcion: String,
    pub monto: f64,
    pub categoria: String,
    pub persona: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResumenImportacion {
    pub importados: usize,
    pub duplicados: usize,
    /// Número de línea y motivo de cada fila descartada.
    pub errores: Vec<(usize, String)>,
}

impl ResumenImportacion {
    pub fn describir(&self) -> String {
        let mut texto = format!("{} gastos importados", self.importados);

        if self.duplicados > 0 {
            texto.push_str(&format!(", {} ya existían", self.duplicados));
        }

        if !self.errores.is_empty() {
            let lineas = self
                .errores
                .iter()
                .take(5)
                .map(|(linea, _)| linea.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let resto = if self.errores.len() > 5 { "…" } else { "" };
            texto.push_str(&format!(
                ", {} filas con errores (líneas {lineas}{resto}): {}",
                self.errores.len(),
                self.errores[0].1
            ));
        }

        texto
    }
}

fn escapar(campo: &str) -> String {
    if campo.contains([SEPARADOR, '"', '\n', '\r']) {
        format!("\"{}\"", campo.replace('"', "\"\""))
    } else {
        campo.to_string()
    }
}

/// Separa una línea en campos, respetando las comillas.
fn separar_campos(linea: &str) -> Result<Vec<String>, String> {
    let mut campos = Vec::new();
    let mut actual = String::new();
    let mut entre_comillas = false;
    let mut caracteres = linea.chars().peekable();

    while let Some(caracter) = caracteres.next() {
        match caracter {
            '"' if entre_comillas => {
                if caracteres.peek() == Some(&'"') {
                    actual.push('"');
                    caracteres.next();
                } else {
                    entre_comillas = false;
                }
            }
            '"' if actual.is_empty() => entre_comillas = true,
            SEPARADOR if !entre_comillas => campos.push(std::mem::take(&mut actual)),
            _ => actual.push(caracter),
        }
    }

    if entre_comillas {
        return Err("Hay comillas sin cerrar".to_string());
    }

    campos.push(actual);
    Ok(campos)
}

fn parsear_monto(texto: &str) -> Option<f64> {
    let texto = texto.trim().replace(['$', ' '], "");
    // "1.234,56" (formato local) o "1234.56".
    let normalizado = if texto.contains(',') {
        texto.replace('.', "").replace(',', ".")
    } else {
        texto
    };

    normalizado
        .parse::<f64>()
        .ok()
        .filter(|monto| monto.is_finite() && *monto > 0.0)
        .map(|monto| (monto * 100.0).round() / 100.0)
}

fn parsear_fila(linea: &str) -> Result<FilaCsv, String> {
    let campos = separar_campos(linea)?;

    let [fecha, descripcion, monto, categoria, persona] = campos.as_slice() else {
        return Err(format!("Se esperaban 5 columnas y hay {}", campos.len()));
    };

    let fecha = fecha.trim().replace('/', "-");
    let fecha = NaiveDate::parse_from_str(&fecha, "%d-%m-%Y")
        .map_err(|_| format!("Fecha inválida: {fecha}"))?
        .format("%d-%m-%Y")
        .to_string();

    let descripcion = descripcion.trim();
    if descripcion.is_empty() {
        return Err("Falta la descripción".to_string());
    }

    let monto = parsear_monto(monto).ok_or_else(|| format!("Monto inválido: {}", monto.trim()))?;

    let nombre_o = |nombre: &str, predeterminado: &str| {
        let nombre = nombre.trim();
        if nombre.is_empty() { predeterminado.to_string() } else { nombre.to_string() }
    };

    Ok(FilaCsv {
        fecha,
        descripcion: descripcion.to_string(),
        monto,
        categoria: nombre_o(categoria, "Sin Categoria"),
        persona: nombre_o(persona, "General"),
    })
}

/// Filas válidas y errores (con número de línea, contando desde 1).
pub fn parsear_csv(texto: &str) -> (Vec<FilaCsv>, Vec<(usize, String)>) {
    let mut filas = Vec::new();
    let mut errores = Vec::new();

    for (indice, linea) in texto.trim_start_matches(BOM).lines().enumerate() {
        let linea = linea.trim_end_matches('\r');

        if linea.trim().is_empty() || (indice == 0 && linea.to_lowercase().starts_with("fecha")) {
            continue;
        }

        match parsear_fila(linea) {
            Ok(fila) => filas.push(fila),
            Err(error) => errores.push((indice + 1, error)),
        }
    }

    (filas, errores)
}

/// Gastos de un período (o todos) como texto CSV, ordenados por fecha.
pub fn generar_csv(conn: &Connection, periodo: Option<(u32, i32)>) -> rusqlite::Result<String> {
    let mut gastos: Vec<_> = crate::repository::obtener_gastos_detalle(conn)?
        .into_iter()
        .filter_map(|gasto| {
            let fecha = NaiveDate::parse_from_str(&gasto.fecha, "%d-%m-%Y").ok()?;
            Some((fecha, gasto))
        })
        .filter(|(fecha, _)| {
            periodo.is_none_or(|(mes, anio)| {
                use chrono::Datelike;
                fecha.month() == mes && fecha.year() == anio
            })
        })
        .collect();

    gastos.sort_by(|(fecha_a, gasto_a), (fecha_b, gasto_b)| fecha_a.cmp(fecha_b).then(gasto_a.id.cmp(&gasto_b.id)));

    let mut csv = format!("{BOM}{ENCABEZADO}\r\n");

    for (_, gasto) in gastos {
        csv.push_str(&format!(
            "{};{};{};{};{}\r\n",
            gasto.fecha,
            escapar(&gasto.descripcion),
            format!("{:.2}", gasto.monto).replace('.', ","),
            escapar(&gasto.categoria),
            escapar(&gasto.persona),
        ));
    }

    Ok(csv)
}

pub fn exportar_csv(conn: &Connection, carpeta: &Path, periodo: Option<(u32, i32)>) -> Result<PathBuf, String> {
    let csv = generar_csv(conn, periodo).map_err(|error| error.to_string())?;

    let nombre = match periodo {
        Some((mes, anio)) => format!("gastos-{anio}-{mes:02}.csv"),
        None => format!("gastos-{}.csv", Local::now().format("%Y-%m-%d")),
    };
    let ruta = carpeta.join(nombre);

    std::fs::write(&ruta, csv).map_err(|error| format!("No se pudo guardar {}: {error}", ruta.display()))?;

    Ok(ruta)
}

fn obtener_o_crear(tx: &Connection, tabla: &str, nombre: &str) -> rusqlite::Result<i32> {
    tx.execute(&format!("INSERT OR IGNORE INTO {tabla} (nombre) VALUES (?1)"), [nombre])?;
    tx.query_row(&format!("SELECT id FROM {tabla} WHERE nombre = ?1"), [nombre], |fila| fila.get(0))
}

/// Inserta las filas válidas; las idénticas a un gasto existente se omiten.
pub fn importar_texto(conn: &Connection, texto: &str) -> rusqlite::Result<ResumenImportacion> {
    let (filas, errores) = parsear_csv(texto);
    let mut resumen = ResumenImportacion { errores, ..Default::default() };

    let tx = conn.unchecked_transaction()?;

    for fila in filas {
        let categoria_id = obtener_o_crear(&tx, "categorias", &fila.categoria)?;
        let persona_id = obtener_o_crear(&tx, "personas", &fila.persona)?;

        let existe: bool = tx.query_row(
            "
            SELECT EXISTS (
                SELECT 1 FROM gastos
                WHERE fecha = ?1 AND descripcion = ?2 AND ABS(monto - ?3) < 0.005
                AND categoria_id = ?4 AND persona_id = ?5
            )
            ",
            (&fila.fecha, &fila.descripcion, fila.monto, categoria_id, persona_id),
            |resultado| resultado.get(0),
        )?;

        if existe {
            resumen.duplicados += 1;
            continue;
        }

        crate::repository::agregar_gasto(&tx, &fila.descripcion, fila.monto, &fila.fecha, categoria_id, persona_id)?;
        resumen.importados += 1;
    }

    tx.commit()?;

    Ok(resumen)
}

pub fn importar_csv(conn: &Connection, ruta: &Path) -> Result<ResumenImportacion, String> {
    let texto = std::fs::read_to_string(ruta)
        .map_err(|error| format!("No se pudo leer {}: {error}", ruta.display()))?;

    importar_texto(conn, &texto).map_err(|error| error.to_string())
}

// --------------------------------------------------
// Copias de seguridad
// --------------------------------------------------

pub fn crear_backup(conn: &Connection, carpeta: &Path) -> Result<PathBuf, String> {
    let base = format!("derroche-backup-{}", Local::now().format("%Y-%m-%d-%H%M%S"));
    let ruta = carpeta.join(format!("{base}.db"));

    // `VACUUM INTO` genera una copia consistente aunque la base esté en uso.
    conn.execute("VACUUM INTO ?1", [ruta.to_string_lossy()])
        .map_err(|error| format!("No se pudo crear la copia: {error}"))?;

    Ok(ruta)
}

/// Reemplaza la base actual por la copia, guardando antes una copia del estado actual.
pub fn restaurar_backup(ruta_backup: &Path, carpeta: &Path) -> Result<PathBuf, String> {
    let copia = Connection::open_with_flags(ruta_backup, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| format!("No se pudo abrir la copia: {error}"))?;

    copia
        .query_row("SELECT COUNT(*) FROM gastos", [], |fila| fila.get::<_, i64>(0))
        .map_err(|_| "El archivo elegido no es una copia de Derroche".to_string())?;
    drop(copia);

    let actual = crate::database::conectar().map_err(|error| error.to_string())?;
    let respaldo = crear_backup(&actual, carpeta)?;
    drop(actual);

    let destino = crate::database::ruta_db().map_err(|error| error.to_string())?;
    std::fs::copy(ruta_backup, &destino).map_err(|error| format!("No se pudo restaurar la copia: {error}"))?;

    // Aplica las migraciones si la copia es de una versión anterior.
    crate::database::conectar_inicializada()?;

    Ok(respaldo)
}

#[cfg(test)]
mod tests {
    use super::{generar_csv, importar_texto, parsear_csv, separar_campos};
    use crate::repository::{agregar_gasto, obtener_gastos_detalle};
    use rusqlite::Connection;

    fn conexion() -> Connection {
        let conexion = Connection::open_in_memory().unwrap();
        crate::database::inicializar_db(&conexion).unwrap();
        conexion
    }

    #[test]
    fn respeta_comillas_y_separadores_dentro_de_los_campos() {
        assert_eq!(
            separar_campos(r#"01-01-2026;"Pan; ""lactal""";10,50;Comida;Ana"#).unwrap(),
            vec!["01-01-2026", "Pan; \"lactal\"", "10,50", "Comida", "Ana"],
        );
        assert!(separar_campos(r#"01-01-2026;"Pan;10"#).is_err());
    }

    #[test]
    fn exportar_e_importar_conserva_los_gastos() {
        let origen = conexion();
        agregar_gasto(&origen, "Pan; \"lactal\"", 1234.5, "02-01-2026", 1, 1).unwrap();
        agregar_gasto(&origen, "Luz", 80.0, "15-02-2026", 1, 1).unwrap();
        let csv = generar_csv(&origen, None).unwrap();

        let destino = conexion();
        let resumen = importar_texto(&destino, &csv).unwrap();
        assert_eq!((resumen.importados, resumen.duplicados, resumen.errores.len()), (2, 0, 0));

        let descripciones = |conexion: &Connection| {
            let mut gastos: Vec<_> = obtener_gastos_detalle(conexion)
                .unwrap()
                .into_iter()
                .map(|gasto| (gasto.fecha, gasto.descripcion, gasto.monto))
                .collect();
            gastos.sort_by(|a, b| a.0.cmp(&b.0));
            gastos
        };
        assert_eq!(descripciones(&origen), descripciones(&destino));

        // Volver a importar el mismo archivo no duplica gastos.
        let resumen = importar_texto(&destino, &csv).unwrap();
        assert_eq!((resumen.importados, resumen.duplicados), (0, 2));
    }

    #[test]
    fn la_copia_de_seguridad_contiene_los_gastos() {
        let conexion = conexion();
        agregar_gasto(&conexion, "Pan", 10.0, "02-01-2026", 1, 1).unwrap();

        let carpeta = std::env::temp_dir().join(format!("derroche-test-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        let ruta = super::crear_backup(&conexion, &carpeta).unwrap();

        let copia = Connection::open(&ruta).unwrap();
        assert_eq!(obtener_gastos_detalle(&copia).unwrap().len(), 1);
        assert_eq!(super::listar(&carpeta, "db").len(), 1);
        std::fs::remove_dir_all(&carpeta).unwrap();
    }

    #[test]
    fn exporta_solo_el_periodo_pedido() {
        let conexion = conexion();
        agregar_gasto(&conexion, "Enero", 10.0, "02-01-2026", 1, 1).unwrap();
        agregar_gasto(&conexion, "Febrero", 10.0, "02-02-2026", 1, 1).unwrap();

        let csv = generar_csv(&conexion, Some((2, 2026))).unwrap();
        assert!(csv.contains("Febrero") && !csv.contains("Enero"));
    }

    #[test]
    fn informa_las_filas_invalidas_y_crea_categorias_nuevas() {
        let conexion = conexion();
        let texto = "fecha;descripcion;monto;categoria;persona\n\
                     31-02-2026;Mal;10;;\n\
                     01-03-2026;Bien;1.234,50;Hogar;Ana\n\
                     01/03/2026;Sin monto;;;\n";

        let (filas, errores) = parsear_csv(texto);
        assert_eq!(filas.len(), 1);
        assert_eq!(filas[0].monto, 1234.5);
        assert_eq!(errores.iter().map(|(linea, _)| *linea).collect::<Vec<_>>(), vec![2, 4]);

        let resumen = importar_texto(&conexion, texto).unwrap();
        assert_eq!(resumen.importados, 1);
        let gastos = obtener_gastos_detalle(&conexion).unwrap();
        assert_eq!((gastos[0].categoria.as_str(), gastos[0].persona.as_str()), ("Hogar", "Ana"));
    }
}
