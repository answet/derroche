pub const MESES: [&str; 12] = [
    "Enero",
    "Febrero",
    "Marzo",
    "Abril",
    "Mayo",
    "Junio",
    "Julio",
    "Agosto",
    "Septiembre",
    "Octubre",
    "Noviembre",
    "Diciembre",
];

pub fn numero_mes(nombre: &str) -> Option<u32> {
    MESES
        .iter()
        .position(|mes| *mes == nombre)
        .map(|indice| indice as u32 + 1)
}

pub fn nombre_mes(numero: u32) -> Option<&'static str> {
    // `checked_sub` evita que el mes 0 desborde al convertirlo a índice.
    numero
        .checked_sub(1)
        .and_then(|indice| MESES.get(indice as usize).copied())
}

pub fn periodo_anterior(mes: u32, anio: i32) -> (u32, i32) {
    if mes <= 1 { (12, anio - 1) } else { (mes - 1, anio) }
}

pub fn periodo_siguiente(mes: u32, anio: i32) -> (u32, i32) {
    if mes >= 12 { (1, anio + 1) } else { (mes + 1, anio) }
}

pub fn anios_alrededor(anio: i32) -> Vec<i32> {
    ((anio - 5)..=(anio + 5)).collect()
}

pub fn formatear_monto(monto: f64) -> String {
    if !monto.is_finite() {
        return "Monto inválido".to_string();
    }

    let negativo = monto < 0.0;
    // Trabajar con centavos evita mostrar `,100` cuando el redondeo supera 99.
    let centavos = (monto.abs() * 100.0).round() as u64;
    let parte_entera = centavos / 100;
    let parte_decimal = centavos % 100;

    let digitos = parte_entera.to_string();
    let mut entero_formateado = String::new();

    for (i, caracter) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            entero_formateado.push('.');
        }

        entero_formateado.push(caracter);
    }

    let signo = if negativo { "-" } else { "" };

    if parte_decimal == 0 {
        format!("{}${}", signo, entero_formateado)
    } else {
        format!("{}${},{:02}", signo, entero_formateado, parte_decimal)
    }
}

/// Para espacios angostos, donde el monto completo no entra.
pub fn formatear_monto_corto(monto: f64) -> String {
    let absoluto = monto.abs();

    // Los límites contemplan el redondeo, para no mostrar "$1000k".
    let (valor, sufijo) = if absoluto < 999.5 {
        return formatear_monto(monto.round());
    } else if absoluto < 999_950.0 {
        (monto / 1_000.0, "k")
    } else {
        (monto / 1_000_000.0, "M")
    };

    // Un solo decimal, que `formatear_monto` completaría con un cero.
    let numero = format!("{:.1}", valor.abs()).replace('.', ",");
    let numero = numero.strip_suffix(",0").unwrap_or(&numero);
    let signo = if monto < 0.0 { "-" } else { "" };

    format!("{signo}${numero}{sufijo}")
}

/// Participación de `parte` en `total`, sin decimales.
pub fn formatear_participacion(parte: f64, total: f64) -> String {
    if total <= 0.0 {
        return "0%".to_string();
    }

    let porcentaje = parte / total * 100.0;

    if porcentaje > 0.0 && porcentaje < 1.0 {
        "<1%".to_string()
    } else {
        format!("{porcentaje:.0}%")
    }
}

pub fn formatear_variacion(porcentaje: f64) -> String {
    format!("{porcentaje:+.1}%").replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::{
        anios_alrededor, formatear_monto, formatear_monto_corto, formatear_participacion,
        formatear_variacion, nombre_mes, numero_mes,
    };

    #[test]
    fn convierte_meses_validos_e_invalidos() {
        assert_eq!(numero_mes("Enero"), Some(1));
        assert_eq!(numero_mes("Diciembre"), Some(12));
        assert_eq!(numero_mes("Mes inválido"), None);
        assert_eq!(nombre_mes(8), Some("Agosto"));
        assert_eq!(nombre_mes(0), None);
    }

    #[test]
    fn formatea_montos_con_separadores_locales() {
        assert_eq!(formatear_monto(1234.5), "$1.234,50");
        assert_eq!(formatear_monto(-10.0), "-$10");
        assert_eq!(formatear_monto(999.999), "$1.000");
    }

    #[test]
    fn abrevia_montos_grandes() {
        assert_eq!(formatear_monto_corto(950.4), "$950");
        assert_eq!(formatear_monto_corto(999.9), "$1k");
        assert_eq!(formatear_monto_corto(45_300.0), "$45,3k");
        assert_eq!(formatear_monto_corto(999_999.0), "$1M");
        assert_eq!(formatear_monto_corto(1_234_567.0), "$1,2M");
    }

    #[test]
    fn formatea_porcentajes() {
        assert_eq!(formatear_participacion(32.0, 100.0), "32%");
        assert_eq!(formatear_participacion(0.2, 100.0), "<1%");
        assert_eq!(formatear_participacion(0.0, 0.0), "0%");
        assert_eq!(formatear_variacion(12.5), "+12,5%");
        assert_eq!(formatear_variacion(-3.0), "-3,0%");
    }

    #[test]
    fn genera_un_rango_de_anios_desplazable() {
        assert_eq!(anios_alrededor(2030), (2025..=2035).collect::<Vec<_>>());
    }
}
