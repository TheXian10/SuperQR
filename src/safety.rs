//! Revisión de seguridad de lo que se lee en un código QR.
//!
//! Los códigos QR se usan mucho para estafas («quishing»): pegan un código falso encima de
//! uno real, o copian un código de pago y cambian a dónde va el dinero. Antes de abrir un
//! enlace o reutilizar un código leído, la app muestra a dónde lleva de verdad y avisa de
//! las señales típicas de engaño. Son avisos, no una garantía: un enlace sin avisos también
//! puede ser falso.

/// Lo que se sabe de un contenido leído.
pub struct Review {
    /// Es un enlace web (http o https).
    pub is_web: bool,
    /// El sitio al que lleva el enlace (solo el nombre, sin la ruta), si es web.
    pub host: Option<String>,
    /// Avisos, ya en el idioma de la interfaz.
    pub warnings: Vec<&'static str>,
    /// No se debe abrir desde la app (esquemas que ejecutan cosas, como `javascript:`).
    pub blocked: bool,
    /// Es un pago o una transferencia.
    pub payment: bool,
}

/// Servicios que acortan enlaces: no dejan ver el destino real.
const SHORTENERS: &[&str] = &[
    "bit.ly", "tinyurl.com", "t.co", "goo.gl", "is.gd", "cutt.ly", "ow.ly", "rebrand.ly", "shorturl.at", "tiny.cc", "rb.gy", "s.id",
    "buff.ly", "t.ly", "v.gd", "qrco.de", "short.io", "bl.ink", "lnkd.in", "shorte.st", "adf.ly", "tr.im", "x.co", "u.to", "clck.ru",
];

/// Archivos que instalan o ejecutan programas.
const INSTALLERS: &[&str] = &[".apk", ".xapk", ".exe", ".msi", ".bat", ".cmd", ".scr", ".ps1", ".vbs", ".jar", ".dmg", ".pkg", ".ipa", ".mobileconfig"];

/// Revisa el texto leído de un código.
pub fn review(text: &str) -> Review {
    use crate::i18n::tr;
    let t = text.trim();
    let lower = t.to_lowercase();
    let mut r = Review { is_web: false, host: None, warnings: Vec::new(), blocked: false, payment: false };

    // Pagos: códigos de pago de bancos (norma EMVCo, como Pix o los de muchos bancos),
    // criptomonedas y pagos por UPI.
    let pay_schemes = ["bitcoin:", "ethereum:", "litecoin:", "monero:", "dogecoin:", "solana:", "tron:", "upi://", "bank:", "payto:"];
    if t.starts_with("000201") || pay_schemes.iter().any(|s| lower.starts_with(s)) || lower.contains("paypal.me/") {
        r.payment = true;
        r.warnings.push(tr("Es un pago o una transferencia: comprueba a quién va el dinero antes de pagar."));
    }

    // Esquemas que no son páginas web y pueden hacer cosas a escondidas.
    let dangerous = ["javascript:", "data:", "file:", "intent:", "vbscript:", "content:"];
    if dangerous.iter().any(|s| lower.starts_with(s)) {
        r.blocked = true;
        r.warnings.push(tr("Este código intenta ejecutar algo en tu dispositivo. Por seguridad, la app no lo abre."));
        return r;
    }

    let is_web = (lower.starts_with("http://") || lower.starts_with("https://")) && !t.contains(char::is_whitespace);
    if !is_web {
        return r;
    }
    r.is_web = true;
    let rest = &t[t.find("://").map(|i| i + 3).unwrap_or(0)..];
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    // Lo que va antes de «@» no es la dirección: se usa para engañar.
    if authority.contains('@') {
        r.warnings.push(tr("El enlace tiene una «@»: lo que va antes es para engañar; el destino real es lo que va después."));
    }
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    let host = if hostport.starts_with('[') {
        hostport.split(']').next().unwrap_or(hostport).trim_start_matches('[').to_string()
    } else {
        hostport.split(':').next().unwrap_or(hostport).to_string()
    }
    .trim_end_matches('.')
    .to_lowercase();
    if host.is_empty() {
        r.warnings.push(tr("El enlace no tiene una dirección válida."));
        return r;
    }

    if lower.starts_with("http://") {
        r.warnings.push(tr("No es una conexión segura (http): otros podrían ver o cambiar lo que envías."));
    }
    let is_ip = host.contains(':') || (host.split('.').count() == 4 && host.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())));
    if is_ip {
        r.warnings.push(tr("La dirección es un número (IP) en vez de un nombre: es raro en sitios de confianza."));
    }
    if host.split('.').any(|l| l.starts_with("xn--")) || !host.is_ascii() {
        r.warnings.push(tr("La dirección usa letras especiales que pueden imitar a otra web conocida."));
    }
    if SHORTENERS.iter().any(|s| host == *s || host.ends_with(&format!(".{s}"))) {
        r.warnings.push(tr("Es un enlace acortado: no se ve a dónde lleva realmente."));
    }
    if !is_ip && host.split('.').count() >= 5 {
        r.warnings.push(tr("La dirección tiene muchas partes: fíjate en el final, que es la web real."));
    }
    let path = rest[authority.len()..].split(['?', '#']).next().unwrap_or("").to_lowercase();
    if INSTALLERS.iter().any(|e| path.ends_with(e)) {
        r.warnings.push(tr("El enlace descarga un programa o una app. No lo instales si no sabes de dónde viene."));
    }
    r.host = Some(host);
    r
}

#[cfg(test)]
mod tests {
    use super::review;

    #[test]
    fn senales_de_engano() {
        assert!(review("https://www.ejemplo.com/a").warnings.is_empty());
        assert_eq!(review("https://www.ejemplo.com/a").host.as_deref(), Some("www.ejemplo.com"));
        assert_eq!(review("https://banco.com@malo.net/x").host.as_deref(), Some("malo.net"));
        assert!(!review("https://banco.com@malo.net/x").warnings.is_empty());
        assert!(!review("http://192.168.0.1/login").warnings.is_empty());
        assert!(!review("https://xn--pypal-4ve.com").warnings.is_empty());
        assert!(!review("https://bit.ly/abc").warnings.is_empty());
        assert!(!review("https://x.com/app.apk").warnings.is_empty());
        assert!(review("javascript:alert(1)").blocked);
        assert!(review("bitcoin:abc?amount=1").payment);
        assert!(!review("Hola").is_web);
    }
}
