//! インストーラーに書く版。Inno Setup の VersionInfoVersion(実行ファイルの版の情報)は数字とピリオドだけを受けるため、
//! 版の文字列(`0.2.0-beta.1` のような先行版を含みうる)から数字だけの版を別に取り出す。

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てのエラー;

/// エディターの版とは、ワークスペースの版(ルートの Cargo.toml の [workspace.package] version)の文字列のことである。
/// 前提: エディターの実行ファイルのクレートは xtask と同じくワークスペースの版を継ぐ。
pub(super) struct エディターの版(&'static str);

impl エディターの版 {
    /// xtask の版はワークスペースの版を継ぐため、xtask を組んだときの版がエディターの版である。
    pub(super) fn ワークスペースの版() -> Self {
        Self(env!("CARGO_PKG_VERSION"))
    }

    /// 版の文字列そのもの。インストーラーのファイル名と「アプリと機能」に出る版に使う。
    pub(super) fn 文字列(&self) -> &'static str {
        self.0
    }

    /// 先行版の印(`-` 以降)とビルドの印(`+` 以降)を除いた、数字とピリオドだけの版。VersionInfoVersion に渡す。
    pub(super) fn 数字だけの版(&self) -> Result<&'static str, インストーラーの組み立てのエラー> {
        let 数字の部分 = self.0.split(['-', '+']).next().unwrap_or_default();
        let 区切りの一覧: Vec<&str> = 数字の部分.split('.').collect();
        let 数字だけか = 区切りの一覧.iter().all(|区切り| !区切り.is_empty() && 区切り.bytes().all(|文字| 文字.is_ascii_digit()));
        if 数字だけか && (1..=4).contains(&区切りの一覧.len()) {
            Ok(数字の部分)
        } else {
            Err(インストーラーの組み立てのエラー::数字だけの版を取り出せない { 版: self.0 })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::エディターの版;

    #[test]
    fn 正式版はそのまま数字だけの版になる() {
        assert_eq!(エディターの版("0.1.0").数字だけの版().ok(), Some("0.1.0"));
    }

    #[test]
    fn 先行版とビルドの印は数字だけの版から除く() {
        assert_eq!(エディターの版("0.2.0-beta.1").数字だけの版().ok(), Some("0.2.0"));
        assert_eq!(エディターの版("1.2.3+abc").数字だけの版().ok(), Some("1.2.3"));
    }

    #[test]
    fn 数字でない区切りや5個以上の区切りは受けない() {
        assert!(エディターの版("1.x.0").数字だけの版().is_err());
        assert!(エディターの版("1.2.3.4.5").数字だけの版().is_err());
        assert!(エディターの版("").数字だけの版().is_err());
    }

    #[test]
    fn ワークスペースの版から数字だけの版を取り出せる() {
        assert!(エディターの版::ワークスペースの版().数字だけの版().is_ok());
    }
}
