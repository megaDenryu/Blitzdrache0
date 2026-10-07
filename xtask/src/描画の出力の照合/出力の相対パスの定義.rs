//! 出力の相対パス: 検証の出力の木の根から、検収の入口が書いたファイル1本までの相対パスを斜線で区切った文字列。
//!
//! 区切りを斜線へ揃えた文字列で持つのは、基準の表のファイルへそのまま書き、読み戻した値と走査で得た値を
//! 同じ鍵として比べるためである。`PathBuf`のまま持つと、Windowsの逆斜線と表の斜線が別の鍵になる。

use std::fmt;
use std::path::{Component, Path};

const 区切り: &str = "/";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 出力の相対パス(String);

impl 出力の相対パス {
    // 木の根からの相対パスから作る。根・ドライブ・`.`・`..`を含むパスと、UTF-8で表せない成分を持つパスは無いことを返す。
    pub(super) fn 相対パスから作る(相対パス: &Path) -> Option<Self> {
        let mut 成分の並び = Vec::new();
        for 成分 in 相対パス.components() {
            let Component::Normal(名前) = 成分 else {
                return None;
            };
            成分の並び.push(名前.to_str()?);
        }
        (!成分の並び.is_empty()).then(|| Self(成分の並び.join(区切り)))
    }

    // 基準の表のファイルの1行から戻す。走査で作る値と同じ規則で確かめるため、斜線で区切り直してから相対パスとして作る。
    pub(super) fn 表の文字列から復元する(文字列: &str) -> Option<Self> {
        Self::相対パスから作る(Path::new(文字列)).filter(|戻した| 戻した.0 == 文字列)
    }
}

impl fmt::Display for 出力の相対パス {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::出力の相対パス;

    #[test]
    fn 区切りを斜線へ揃える() {
        let パス = 出力の相対パス::相対パスから作る(&Path::new("照合の見本").join("甲.raw"));
        assert_eq!(パス.map(|相対パス| 相対パス.to_string()), Some("照合の見本/甲.raw".to_string()));
    }

    #[test]
    fn 親へ上がるパスと根から始まるパスを拒む() {
        assert!(出力の相対パス::相対パスから作る(Path::new("../外")).is_none());
        assert!(出力の相対パス::表の文字列から復元する("/照合の見本/甲.raw").is_none());
        assert!(出力の相対パス::表の文字列から復元する("").is_none());
    }
}
