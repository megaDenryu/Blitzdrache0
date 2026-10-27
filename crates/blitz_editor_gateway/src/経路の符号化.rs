//! 経路のパーセント符号化。axum の経路は符号化された形で照合するため、日本語の経路は符号化した形で登録する。

/// 経路を UTF-8 のバイトごとにパーセント符号へ直す。英数字・`-`・`.`・`_`・`~`・`/` はそのままにする。
pub(crate) fn パーセント符号化する(経路: &str) -> String {
    let mut 符号化した経路 = String::new();
    for バイト in 経路.bytes() {
        if バイト.is_ascii_alphanumeric() || matches!(バイト, b'-' | b'.' | b'_' | b'~' | b'/') {
            符号化した経路.push(char::from(バイト));
        } else {
            符号化した経路.push_str(&format!("%{バイト:02X}"));
        }
    }
    符号化した経路
}
