//! 出力の相対パス: 検証の出力の木の根から、検収の入口が書いたファイル1本までの相対パスを斜線で区切った文字列。
//!
//! 区切りを斜線へ揃えた文字列で持つのは、基準の表のファイルへそのまま書き、読み戻した値と走査で得た値を
//! 同じ鍵として比べるためである。`PathBuf`のまま持つと、Windowsの逆斜線と表の斜線が別の鍵になる。

use std::fmt;

use blitz_file::相対ファイルパス;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 出力の相対パス(String);

impl 出力の相対パス {
    // 木の根からの相対ファイルパスから作る。表記は斜線で区切った相対ファイルパスの表記そのものである。
    pub(super) fn 相対ファイルパスから作る(相対パス: &相対ファイルパス) -> Self {
        Self(相対パス.to_string())
    }

    // 基準の表のファイルの1行から戻す。走査で作る値と同じ規則で確かめるため、相対ファイルパスとして読み、表記が同じに戻るときだけ受ける。
    pub(super) fn 表の文字列から復元する(文字列: &str) -> Option<Self> {
        let 相対パス = 相対ファイルパス::斜線で区切った表記から確かめて作る(文字列).ok()?;
        Some(Self::相対ファイルパスから作る(&相対パス)).filter(|戻した| 戻した.0 == 文字列)
    }
}

impl fmt::Display for 出力の相対パス {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::出力の相対パス;

    #[test]
    fn 斜線で区切った表記を受けて表記のまま戻す() {
        let パス = 出力の相対パス::表の文字列から復元する("照合の見本/甲.raw");
        assert_eq!(パス.map(|相対パス| 相対パス.to_string()), Some("照合の見本/甲.raw".to_string()));
    }

    #[test]
    fn 親へ上がるパスと根から始まるパスと逆斜線を拒む() {
        assert!(出力の相対パス::表の文字列から復元する("../外").is_none());
        assert!(出力の相対パス::表の文字列から復元する("/照合の見本/甲.raw").is_none());
        assert!(出力の相対パス::表の文字列から復元する("照合の見本\\甲.raw").is_none());
        assert!(出力の相対パス::表の文字列から復元する("").is_none());
    }
}
