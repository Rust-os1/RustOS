//! Suporte básico a Unicode/acentuação/alfabetos (mapeamento para fallback).

pub fn normalizar_para_bitmap(ch: char) -> char {
    match ch {
        // Acentuação latina comum
        'á'|'à'|'â'|'ã'|'ä'|'Á'|'À'|'Â'|'Ã'|'Ä' => if ch.is_uppercase() { 'A' } else { 'a' },
        'é'|'è'|'ê'|'ë'|'É'|'È'|'Ê'|'Ë' => if ch.is_uppercase() { 'E' } else { 'e' },
        'í'|'ì'|'î'|'ï'|'Í'|'Ì'|'Î'|'Ï' => if ch.is_uppercase() { 'I' } else { 'i' },
        'ó'|'ò'|'ô'|'õ'|'ö'|'Ó'|'Ò'|'Ô'|'Õ'|'Ö' => if ch.is_uppercase() { 'O' } else { 'o' },
        'ú'|'ù'|'û'|'ü'|'Ú'|'Ù'|'Û'|'Ü' => if ch.is_uppercase() { 'U' } else { 'u' },
        'ç'|'Ç' => if ch == 'Ç' { 'C' } else { 'c' },
        'ñ'|'Ñ' => if ch == 'Ñ' { 'N' } else { 'n' },
        _ => ch,
    }
}

pub fn eh_unicode_suportado(ch: char) -> bool {
    // Suporte: ASCII básico + latin-1 acentuado comum (via fallback/normalização)
    (ch as u32) <= 0x024F
}
