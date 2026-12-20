use rusqlite::Connection;
use chrono::NaiveDate;
use crate::models::{Categoria, GastoDetalle, Persona, TotalMensual, GastoPorCategoria, GastoPorPersona, Configuracion, IngresoMensual};

pub const CATEGORIA_SIN_CATEGORIA_ID: i32 = 1;
pub const PERSONA_GENERAL_ID: i32 = 1;

pub fn agregar_categoria(
    conn: &Connection,
    nombre: &str,
    ) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO categorias (nombre) VALUES (?1)",
        [nombre],
    )?;

    Ok(())
}

pub fn obtener_categorias(
    conn: &Connection,
    ) -> rusqlite::Result<Vec<Categoria>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre FROM categorias"
    )?;

    let categorias = stmt
        .query_map([], |row| {
            Ok(Categoria {
                id: row.get(0)?,
                nombre: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(categorias)
}

pub fn eliminar_categoria(conn: &Connection, id: i32) -> rusqlite::Result<()> {
    if id == CATEGORIA_SIN_CATEGORIA_ID {
        return  Err(rusqlite::Error::InvalidParameterName(
            "No se puede eliminar 'Sin Categoria'".to_string(),
        ));
    }

    let tx = conn.unchecked_transaction()?;

    tx.execute(
        "
        UPDATE gastos
        SET categoria_id = ?1
        WHERE categoria_id = ?2
        ",
        (CATEGORIA_SIN_CATEGORIA_ID, id),
    )?;

    tx.execute(
        "
        DELETE FROM categorias
        WHERE id = ?1
        ",
        [id],
    )?;

    tx.commit()?;

    Ok(())
}

pub fn agregar_persona(conn: &Connection, nombre: &str) -> rusqlite::Result<()> {
    conn.execute(
        "
        INSERT INTO personas (nombre) VALUES (?1)
        ",
        [nombre],
    )?;

    Ok(())
}

pub fn obtener_personas(conn: &Connection) -> rusqlite::Result<Vec<Persona>> {
    let mut stmt = conn.prepare("SELECT id, nombre FROM personas")?;

    let personas = stmt
        .query_map([], |row| {
            Ok(Persona {
                id: row.get(0)?,
                nombre: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(personas)
}

pub fn eliminar_persona(conn: &Connection, id: i32) -> rusqlite::Result<()> {

    if id == PERSONA_GENERAL_ID {
        return Err(rusqlite::Error::InvalidParameterName(
            "No se puede eliminar 'General'".to_string(),
        ));
    }

    let tx = conn.unchecked_transaction()?;

    tx.execute(
        "
        UPDATE gastos
        SET persona_id = ?1
        WHERE persona_id = ?2
        ",
        (PERSONA_GENERAL_ID, id),
    )?;

    tx.execute(
        "
        DELETE FROM personas
        WHERE id = ?1
        ",
        [id],
    )?;

    tx.commit()?;

    Ok(())
}

pub fn agregar_gasto(
    conn: &Connection,
    descripcion: &str,
    monto: f64,
    fecha: &str,
    categoria_id: i32,
    persona_id: i32
    ) -> rusqlite::Result<()> {

    validar_datos_gasto(monto, fecha)?;

    conn.execute(
        "
        INSERT INTO gastos
        (descripcion, monto, fecha, categoria_id, persona_id)
        VALUES (?1, ?2, ?3, ?4, ?5)
        ",
        (
            descripcion,
            monto,
            fecha,
            categoria_id,
            persona_id,
        ),
    )?;

    Ok(())
}

pub fn eliminar_gasto(conn: &Connection, id: i32) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM gastos WHERE id = ?1",
        [id],
        )?;

    Ok(())
}

pub fn actualizar_gasto(
    conn: &Connection,
    id: i32,
    descripcion: &str,
    monto: f64,
    fecha: &str,
    categoria_id: i32,
    persona_id: i32,
) -> rusqlite::Result<()> {
    validar_datos_gasto(monto, fecha)?;

    conn.execute(
        "
        UPDATE gastos
        SET
            descripcion = ?1,
            monto = ?2,
            fecha = ?3,
            categoria_id = ?4,
            persona_id = ?5
        WHERE id = ?6
        ",
        (
            descripcion,
            monto,
            fecha,
            categoria_id,
            persona_id,
            id,
        ),
    )?;

    Ok(())
}

fn validar_datos_gasto(monto: f64, fecha: &str) -> rusqlite::Result<()> {
    if !monto.is_finite() || monto <= 0.0 {
        return Err(rusqlite::Error::InvalidParameterName(
            "El monto debe ser finito y mayor a cero".to_string(),
        ));
    }

    NaiveDate::parse_from_str(fecha, "%d-%m-%Y").map_err(|_| {
        rusqlite::Error::InvalidParameterName(
            "La fecha debe tener el formato DD-MM-AAAA y ser válida".to_string(),
        )
    })?;

    Ok(())
}

pub fn obtener_gastos_detalle(conn: &Connection) -> rusqlite::Result<Vec<GastoDetalle>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            gastos.id,
            gastos.descripcion,
            gastos.monto,
            gastos.fecha,
            categorias.nombre,
            personas.nombre,
            gastos.compra_id
        FROM gastos
        JOIN categorias
            ON gastos.categoria_id = categorias.id
        JOIN personas
            ON gastos.persona_id = personas.id
        "
        )?;

    let gastos = stmt
        .query_map([], |row| {
            Ok(GastoDetalle {
                id: row.get(0)?,
                descripcion: row.get(1)?,
                monto: row.get(2)?,
                fecha: row.get(3)?,
                categoria: row.get(4)?,
                persona: row.get(5)?,
                compra_id: row.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(gastos)
}

pub fn obtener_total_mes(
    conn: &Connection,
    mes: u32,
    anio: i32,
) -> rusqlite::Result<f64> {
    let mut stmt = conn.prepare(
        "
        SELECT COALESCE(SUM(monto), 0)
        FROM gastos
        WHERE CAST(substr(fecha, 4, 2) AS INTEGER) = ?1
        AND CAST(substr(fecha, 7, 4) AS INTEGER) = ?2
        "
    )?;

    let total = stmt.query_row((mes, anio), |row| row.get(0))?;

    Ok(total)
}

pub fn obtener_mayor_gasto_mes(
    conn: &Connection,
    mes: u32,
    anio: i32,
) -> rusqlite::Result<Option<GastoDetalle>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            gastos.id,
            gastos.descripcion,
            gastos.monto,
            gastos.fecha,
            categorias.nombre,
            personas.nombre,
            gastos.compra_id
        FROM gastos
        JOIN categorias
            ON gastos.categoria_id = categorias.id
        JOIN personas
            ON gastos.persona_id = personas.id
        WHERE CAST(substr(gastos.fecha, 4, 2) AS INTEGER) = ?1
        AND CAST(substr(gastos.fecha, 7, 4) AS INTEGER) = ?2
        ORDER BY gastos.monto DESC
        LIMIT 1
        "
    )?;

    let mut filas = stmt.query((mes, anio))?;

    if let Some(row) = filas.next()? {
        Ok(Some(GastoDetalle {
            id: row.get(0)?,
            descripcion: row.get(1)?,
            monto: row.get(2)?,
            fecha: row.get(3)?,
            categoria: row.get(4)?,
            persona: row.get(5)?,
            compra_id: row.get(6)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn obtener_totales_mensuales(
    conn: &Connection,
) -> rusqlite::Result<Vec<TotalMensual>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            CAST(substr(fecha, 4, 2) AS INTEGER) AS mes,
            CAST(substr(fecha, 7, 4) AS INTEGER) AS anio,
            SUM(monto) AS total
        FROM gastos
        GROUP BY anio, mes
        ORDER BY anio, mes
        "
    )?;

    let totales = stmt
        .query_map([], |row| {
            Ok(TotalMensual {
                mes: row.get(0)?,
                anio: row.get(1)?,
                total: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(totales)
}

pub fn guardar_ingreso(
    conn: &Connection,
    mes: u32,
    anio: i32,
    monto: f64,
) -> rusqlite::Result<()> {
    if !monto.is_finite() || monto < 0.0 {
        return Err(rusqlite::Error::InvalidParameterName(
            "El ingreso debe ser finito y no puede ser negativo".to_string(),
        ));
    }

    conn.execute(
        "
        INSERT INTO ingresos (mes, anio, monto)
        VALUES (?1, ?2, ?3)
        ON CONFLICT (anio, mes) DO UPDATE SET monto = excluded.monto
        ",
        (mes, anio, monto),
    )?;

    Ok(())
}

pub fn eliminar_ingreso(conn: &Connection, mes: u32, anio: i32) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM ingresos WHERE mes = ?1 AND anio = ?2",
        (mes, anio),
    )?;

    Ok(())
}

/// Ingresos cargados, del más antiguo al más reciente.
pub fn obtener_ingresos(conn: &Connection) -> rusqlite::Result<Vec<IngresoMensual>> {
    let mut stmt = conn.prepare("SELECT mes, anio, monto FROM ingresos ORDER BY anio, mes")?;

    let ingresos = stmt
        .query_map([], |row| {
            Ok(IngresoMensual {
                mes: row.get(0)?,
                anio: row.get(1)?,
                monto: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(ingresos)
}

pub fn obtener_gastos_por_categoria(
    conn: &Connection,
    mes: u32,
    anio: i32,
) -> rusqlite::Result<Vec<GastoPorCategoria>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            categorias.nombre,
            SUM(gastos.monto) AS total
        FROM gastos
        JOIN categorias
            ON gastos.categoria_id = categorias.id
        WHERE
            CAST(substr(gastos.fecha, 4, 2) AS INTEGER) = ?1
            AND CAST(substr(gastos.fecha, 7, 4) AS INTEGER) = ?2
        GROUP BY categorias.id, categorias.nombre
        ORDER BY total DESC
        "
    )?;

    let gastos = stmt
        .query_map((mes, anio), |row| {
            Ok(GastoPorCategoria {
                categoria: row.get(0)?,
                total: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(gastos)
}

pub fn obtener_gastos_por_persona(
    conn: &Connection,
    mes: u32,
    anio: i32,
) -> rusqlite::Result<Vec<GastoPorPersona>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            personas.nombre,
            SUM(gastos.monto) AS total
        FROM gastos
        JOIN personas
            ON gastos.persona_id = personas.id
        WHERE
            CAST(substr(gastos.fecha, 4, 2) AS INTEGER) = ?1
            AND CAST(substr(gastos.fecha, 7, 4) AS INTEGER) = ?2
        GROUP BY personas.id, personas.nombre
        ORDER BY total DESC
        "
    )?;

    let gastos = stmt
        .query_map((mes, anio), |row| {
            Ok(GastoPorPersona {
                persona: row.get(0)?,
                total: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(gastos)
}

pub fn obtener_configuracion(
    conn: &Connection,
) -> rusqlite::Result<Configuracion> {
    let mut stmt = conn.prepare(
        "
        SELECT mes_default, anio_default
        FROM configuracion
        WHERE id = 1
        "
    )?;

    stmt.query_row([], |row| {
        Ok(Configuracion {
            mes_default: row.get(0)?,
            anio_default: row.get(1)?,
        })
    })
}

pub fn actualizar_configuracion(
    conn: &Connection,
    mes_default: u32,
    anio_default: i32,
) -> rusqlite::Result<()> {
    conn.execute(
        "
        UPDATE configuracion
        SET
            mes_default = ?1,
            anio_default = ?2
        WHERE id = 1
        ",
        (mes_default, anio_default),
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        agregar_categoria, agregar_gasto, eliminar_categoria, eliminar_ingreso, guardar_ingreso,
        obtener_categorias, obtener_gastos_detalle, obtener_ingresos,
    };
    use crate::models::IngresoMensual;
    use rusqlite::Connection;

    fn conexion() -> Connection {
        let conexion = Connection::open_in_memory().unwrap();
        crate::database::inicializar_db(&conexion).unwrap();
        conexion
    }

    #[test]
    fn rechaza_montos_no_finitos_y_fechas_invalidas() {
        let conexion = conexion();

        assert!(agregar_gasto(&conexion, "Prueba", f64::NAN, "01-01-2026", 1, 1).is_err());
        assert!(agregar_gasto(&conexion, "Prueba", 10.0, "31-02-2026", 1, 1).is_err());
        assert!(agregar_gasto(&conexion, "Prueba", 10.0, "29-02-2024", 1, 1).is_ok());
    }

    #[test]
    fn guarda_un_solo_ingreso_por_mes() {
        let conexion = conexion();
        guardar_ingreso(&conexion, 3, 2026, 100.0).unwrap();
        guardar_ingreso(&conexion, 12, 2025, 80.0).unwrap();
        guardar_ingreso(&conexion, 3, 2026, 150.0).unwrap();
        assert!(guardar_ingreso(&conexion, 4, 2026, -1.0).is_err());
        assert!(guardar_ingreso(&conexion, 4, 2026, f64::NAN).is_err());

        assert_eq!(obtener_ingresos(&conexion).unwrap(), vec![
            IngresoMensual { mes: 12, anio: 2025, monto: 80.0 },
            IngresoMensual { mes: 3, anio: 2026, monto: 150.0 },
        ]);

        eliminar_ingreso(&conexion, 3, 2026).unwrap();
        assert_eq!(obtener_ingresos(&conexion).unwrap().len(), 1);
    }

    #[test]
    fn eliminar_categoria_reasigna_sus_gastos() {
        let conexion = conexion();
        agregar_categoria(&conexion, "Comida").unwrap();
        let id = obtener_categorias(&conexion)
            .unwrap()
            .into_iter()
            .find(|categoria| categoria.nombre == "Comida")
            .unwrap()
            .id;
        agregar_gasto(&conexion, "Pan", 10.0, "01-01-2026", id, 1).unwrap();

        eliminar_categoria(&conexion, id).unwrap();

        let gastos = obtener_gastos_detalle(&conexion).unwrap();
        assert_eq!(gastos.len(), 1);
        assert_eq!(gastos[0].categoria, "Sin Categoria");
    }
}
