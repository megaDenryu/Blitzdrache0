//! 照合のラベル: 内容ハッシュの表1つを名指す、コマンド行で渡す名前。表を書くファイルの名前がここから決まる。
//!
//! 使える文字をASCIIの英数字と下線と横線に限るのは、ラベルがそのままファイル名の一部になるためである。
//! 区切りや`..`を含む名前を受け取ると、表が置き場の外へ書かれる。

use std::fmt;
use std::path::PathBuf;

use super::照合のエラー::焼いた実行時形式の照合のエラー;

const 表のファイルの拡張子: &str = "txt";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 照合のラベル(String);

impl 照合のラベル {
    pub(super) fn 生成する(文字列: &str) -> Result<Self, 焼いた実行時形式の照合のエラー> {
        if 文字列.is_empty() {
            return Err(焼いた実行時形式の照合のエラー::ラベルが空である);
        }
        if let Some(文字) = 文字列.chars().find(|文字| !(文字.is_ascii_alphanumeric() || *文字 == '_' || *文字 == '-')) {
            return Err(焼いた実行時形式の照合のエラー::ラベルが使えない文字を含む { ラベル: 文字列.to_string(), 文字 });
        }
        Ok(Self(文字列.to_string()))
    }

    // 表を書くファイルの名前。拡張子をここが持つのは、ラベルからファイル名を導く規則がこの型の持ち物だからである。
    // ラベルは点を含まないため、拡張子を足す操作がラベルの一部を拡張子と取り違えることは無い。
    pub(super) fn 表のファイル名(&self) -> PathBuf {
        PathBuf::from(&self.0).with_extension(表のファイルの拡張子)
    }
}

impl fmt::Display for 照合のラベル {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 英数字と下線と横線のラベルを受け取る() {
        assert!(照合のラベル::生成する("baseline_7091ef9b-1").is_ok());
    }

    #[test]
    fn 空のラベルと区切りを含むラベルを拒む() {
        assert!(matches!(照合のラベル::生成する(""), Err(焼いた実行時形式の照合のエラー::ラベルが空である)));
        assert!(matches!(照合のラベル::生成する("../外"), Err(焼いた実行時形式の照合のエラー::ラベルが使えない文字を含む { .. })));
    }
}
