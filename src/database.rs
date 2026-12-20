use chrono::{Datelike, Local};
use directories::ProjectDirs;
use rusqlite::{Connection, Result};
use std::path::PathBuf;

/// Ruta de `derroche.db` dentro del directorio de datos de la aplicación.
pub fn ruta_db() -> Result<PathBuf> {
    let project_dirs = ProjectDirs::from("", "", "Derroche")
        .ok_or_else(|| {
            rusqlite::Error::InvalidPath(
                "No se pudo determinar el directorio de datos".into(),
            )
        })?;

    let directorio = project_dirs.data_local_dir();

    std::fs::create_dir_all(directorio)
        .map_err(|_| {
            rusqlite::Error::InvalidPath(
                directorio.to_path_buf(),
            )
        })?;

    Ok(directorio.join("derroche.db"))
}

pub fn conectar() -> Result<Connection> {
    let conexion = Connection::open(ruta_db()?)?;

    conexion.execute("PRAGMA foreign_keys = ON", [])?;

    Ok(conexion)
}

pub fn conectar_inicializada() -> Result<Connection, String> {
    let conexion = conectar().map_err(|error| error.to_string())?;

    // Las operaciones pueden ejecutarse antes de que la app haya cargado datos iniciales.
    inicializar_db(&conexion).map_err(|error| error.to_string())?;

    Ok(conexion)
}

pub fn inicializar_db(conexion: &Connection) -> rusqlite::Result<()> {
    conexion.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS categorias (
            id INTEGER PRIMARY KEY,
            nombre TEXT NOT NULL UNIQUE
        );

        CREATE TABLE IF NOT EXISTS personas (
            id INTEGER PRIMARY KEY,
            nombre TEXT NOT NULL UNIQUE
        );

        CREATE TABLE IF NOT EXISTS gastos (
            id INTEGER PRIMARY KEY,
            descripcion TEXT NOT NULL,
            monto REAL NOT NULL CHECK(monto > 0),
            fecha TEXT NOT NULL,
            categoria_id INTEGER NOT NULL,
            persona_id INTEGER NOT NULL,

            FOREIGN KEY (categoria_id)
                REFERENCES categorias(id),

            FOREIGN KEY (persona_id)
                REFERENCES personas(id)
        );

        CREATE TABLE IF NOT EXISTS configuracion (
            id INTEGER PRIMARY KEY,
            mes_default INTEGER NOT NULL,
            anio_default INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS ingresos (
            mes INTEGER NOT NULL CHECK(mes BETWEEN 1 AND 12),
            anio INTEGER NOT NULL,
            monto REAL NOT NULL CHECK(monto >= 0),
            PRIMARY KEY (anio, mes)
        );

        CREATE TABLE IF NOT EXISTS compras_cuotas (
            id INTEGER PRIMARY KEY,
            descripcion TEXT NOT NULL,
            total REAL NOT NULL CHECK(total > 0),
            interes REAL NOT NULL DEFAULT 0 CHECK(interes >= 0),
            cuotas INTEGER NOT NULL CHECK(cuotas >= 2)
        );

        CREATE TABLE IF NOT EXISTS recurrentes (
            id INTEGER PRIMARY KEY,
            descripcion TEXT NOT NULL,
            monto REAL NOT NULL CHECK(monto > 0),
            dia INTEGER NOT NULL CHECK(dia BETWEEN 1 AND 31),
            categoria_id INTEGER NOT NULL REFERENCES categorias(id),
            persona_id INTEGER NOT NULL REFERENCES personas(id),
            activo INTEGER NOT NULL DEFAULT 1,
            -- Los períodos hasta este inclusive no se proponen (alta o reanudación).
            ultimo_mes INTEGER NOT NULL CHECK(ultimo_mes BETWEEN 1 AND 12),
            ultimo_anio INTEGER NOT NULL
        );

        -- Períodos de cada recurrente ya cargados u omitidos.
        CREATE TABLE IF NOT EXISTS recurrentes_resueltos (
            recurrente_id INTEGER NOT NULL REFERENCES recurrentes(id) ON DELETE CASCADE,
            mes INTEGER NOT NULL CHECK(mes BETWEEN 1 AND 12),
            anio INTEGER NOT NULL,
            PRIMARY KEY (recurrente_id, anio, mes)
        );

        CREATE INDEX IF NOT EXISTS idx_gastos_mes_anio
        ON gastos (
            CAST(substr(fecha, 4, 2) AS INTEGER),
            CAST(substr(fecha, 7, 4) AS INTEGER)
        );
        ",
    )?;

    agregar_columna_si_falta(
        conexion,
        "gastos",
        "compra_id",
        "INTEGER REFERENCES compras_cuotas(id) ON DELETE CASCADE",
    )?;
    agregar_columna_si_falta(conexion, "gastos", "numero_cuota", "INTEGER")?;
    agregar_columna_si_falta(
        conexion,
        "gastos",
        "recurrente_id",
        "INTEGER REFERENCES recurrentes(id) ON DELETE SET NULL",
    )?;

    conexion.execute(
        "INSERT OR IGNORE INTO categorias (id, nombre) VALUES (1, 'Sin Categoria')",
        [],
    )?;

    conexion.execute(
        "INSERT OR IGNORE INTO personas (id, nombre) VALUES (1, 'General')",
        [],
    )?;

    let hoy = Local::now().date_naive();

    conexion.execute(
        "INSERT OR IGNORE INTO configuracion (id, mes_default, anio_default) VALUES (1, ?1, ?2)",
        (hoy.month(), hoy.year()),
    )?;

    Ok(())
}

/// Las bases creadas por versiones anteriores no tienen las columnas nuevas.
fn agregar_columna_si_falta(
    conexion: &Connection,
    tabla: &str,
    columna: &str,
    definicion: &str,
) -> rusqlite::Result<()> {
    let existe = conexion
        .prepare(&format!("PRAGMA table_info({tabla})"))?
        .query_map([], |fila| fila.get::<_, String>(1))?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .iter()
        .any(|nombre| nombre == columna);

    if !existe {
        conexion.execute_batch(&format!("ALTER TABLE {tabla} ADD COLUMN {columna} {definicion}"))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::inicializar_db;
    use crate::repository::{actualizar_configuracion, obtener_configuracion};
    use chrono::{Datelike, Local};
    use rusqlite::Connection;

    #[test]
    fn usa_el_periodo_actual_solo_en_bases_nuevas() {
        let conexion = Connection::open_in_memory().unwrap();
        inicializar_db(&conexion).unwrap();

        let hoy = Local::now().date_naive();
        let configuracion = obtener_configuracion(&conexion).unwrap();
        assert_eq!(configuracion.mes_default, hoy.month());
        assert_eq!(configuracion.anio_default, hoy.year());

        actualizar_configuracion(&conexion, 3, 2020).unwrap();
        inicializar_db(&conexion).unwrap();

        let configuracion = obtener_configuracion(&conexion).unwrap();
        assert_eq!(configuracion.mes_default, 3);
        assert_eq!(configuracion.anio_default, 2020);
    }

    #[test]
    fn actualiza_bases_anteriores_sin_perder_gastos() {
        let conexion = Connection::open_in_memory().unwrap();
        conexion
            .execute_batch(
                "
                CREATE TABLE categorias (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL UNIQUE);
                CREATE TABLE personas (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL UNIQUE);
                CREATE TABLE gastos (
                    id INTEGER PRIMARY KEY,
                    descripcion TEXT NOT NULL,
                    monto REAL NOT NULL CHECK(monto > 0),
                    fecha TEXT NOT NULL,
                    categoria_id INTEGER NOT NULL,
                    persona_id INTEGER NOT NULL
                );
                INSERT INTO categorias VALUES (1, 'Sin Categoria');
                INSERT INTO personas VALUES (1, 'General');
                INSERT INTO gastos VALUES (1, 'Pan', 10.0, '01-01-2026', 1, 1);
                ",
            )
            .unwrap();

        inicializar_db(&conexion).unwrap();
        inicializar_db(&conexion).unwrap();

        let gastos = crate::repository::obtener_gastos_detalle(&conexion).unwrap();
        assert_eq!(gastos.len(), 1);
        assert_eq!(gastos[0].compra_id, None);
    }
}
