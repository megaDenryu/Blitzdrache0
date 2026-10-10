//! 保存済み対照の先頭行を読み、比較対象の深度契約と遠クリップが一致することを確かめる工程。

use blitz_file::絶対ファイルパス;

use super::super::error::逆Z検収Error;
use crate::verify::検証の出力ルート;

const 期待する対照の深度契約: &str = "depth-contract=standard-z far=10000";

pub(super) fn check対照の深度契約(出力ルート: &検証の出力ルート) -> Result<(), 逆Z検収Error> {
    let パス = 出力ルート.置き場().逆向き深度の検収().対照の由来();
    let 内容 = パス.try_文字列として読む().map_err(|誤り| 逆Z検収Error::from由来を読めなかった誤り(パス.clone(), 誤り))?;
    check対照の深度契約の先頭行(&内容)
}

fn check対照の深度契約の先頭行(内容: &str) -> Result<(), 逆Z検収Error> {
    let 実際 = 内容.lines().next().unwrap_or("");
    if 実際 != 期待する対照の深度契約 {
        return Err(逆Z検収Error::対照の深度契約が違う {
            期待: 期待する対照の深度契約,
            実際: 実際.to_string(),
        });
    }
    Ok(())
}

impl 逆Z検収Error {
    fn from由来を読めなかった誤り(パス: 絶対ファイルパス, 誤り: std::io::Error) -> Self {
        if 誤り.kind() == std::io::ErrorKind::NotFound {
            逆Z検収Error::対照の由来が無い(パス)
        } else {
            逆Z検収Error::対照の由来を読めなかった { パス, 誤り }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::check対照の深度契約の先頭行;

    #[test]
    fn 遠クリップが違う対照を拒む() {
        assert!(check対照の深度契約の先頭行("depth-contract=standard-z far=2000\ncommit=x").is_err());
    }

    #[test]
    fn 期待する契約の対照を受け入れる() {
        assert!(check対照の深度契約の先頭行("depth-contract=standard-z far=10000\ncommit=x").is_ok());
    }
}
