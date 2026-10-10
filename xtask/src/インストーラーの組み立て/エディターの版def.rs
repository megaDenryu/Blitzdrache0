//! インストーラーに書く版。Inno Setup の VersionInfoVersion(実行ファイルの版の情報)は数字とピリオドだけを受けるため、
//! 版の文字列(`0.2.0-beta.1` のような先行版を含みうる)から数字だけの版を別に取り出す。

use super::インストーラーの組み立てerrordef::インストーラーの組み立てError;

/// 数字だけの版が持てる、ピリオドで区切った数字の個数の範囲。VersionInfoVersion は4個までを受ける。
const 数字の個数の範囲: std::ops::RangeInclusive<usize> = 1..=4;

/// エディターの版とは、ワークスペースの版(ルートの Cargo.toml の [workspace.package] version)の文字列と、そこから取り出した数字だけの版の組のことである。
/// 作る関数は検証を通った版だけを返すため、数字だけの版を取り出せない版はこの型の値にならない。
/// 前提: エディターの実行ファイルのクレートは xtask と同じくワークスペースの版を継ぐ。
pub(super) struct エディターの版 {
    文字列: &'static str,
    数字だけの版: &'static str,
}

impl エディターの版 {
    /// xtask の版はワークスペースの版を継ぐため、xtask を組んだときの版がエディターの版である。
    pub(super) fn try_ワークスペースの版() -> Result<Self, インストーラーの組み立てError> {
        Self::try_from版の文字列(env!("CARGO_PKG_VERSION"))
    }

    /// 先行版の印(`-` 以降)とビルドの印(`+` 以降)を除いた部分が、数字だけの区切りを1個から4個並べた形かを確かめて作る。
    fn try_from版の文字列(文字列: &'static str) -> Result<Self, インストーラーの組み立てError> {
        let 数字の部分 = 文字列.split(['-', '+']).next().unwrap_or_default();
        let 区切りの一覧: Vec<&str> = 数字の部分.split('.').collect();
        let 数字だけか = 区切りの一覧.iter().all(|区切り| !区切り.is_empty() && 区切り.bytes().all(|文字| 文字.is_ascii_digit()));
        if 数字だけか && 数字の個数の範囲.contains(&区切りの一覧.len()) {
            Ok(Self {
                文字列, 数字だけの版: 数字の部分
            })
        } else {
            Err(インストーラーの組み立てError::数字だけの版を取り出せない { 版: 文字列 })
        }
    }

    /// 版の文字列そのもの。インストーラーのファイル名と「アプリと機能」に出る版に使う。
    pub(super) fn 文字列(&self) -> &'static str {
        self.文字列
    }

    /// 数字とピリオドだけの版。VersionInfoVersion に渡す。
    pub(super) fn 数字だけの版(&self) -> &'static str {
        self.数字だけの版
    }
}

#[cfg(test)]
mod tests {
    use super::エディターの版;

    fn 数字だけの版を取り出す(文字列: &'static str) -> Option<&'static str> {
        エディターの版::try_from版の文字列(文字列).ok().map(|版| 版.数字だけの版())
    }

    #[test]
    fn 正式版はそのまま数字だけの版になる() {
        assert_eq!(数字だけの版を取り出す("0.1.0"), Some("0.1.0"));
    }

    #[test]
    fn 先行版とビルドの印は数字だけの版から除く() {
        assert_eq!(数字だけの版を取り出す("0.2.0-beta.1"), Some("0.2.0"));
        assert_eq!(数字だけの版を取り出す("1.2.3+abc"), Some("1.2.3"));
    }

    #[test]
    fn 区切りが1個と4個ちょうどの版は受ける() {
        assert_eq!(数字だけの版を取り出す("7"), Some("7"));
        assert_eq!(数字だけの版を取り出す("1.2.3.4"), Some("1.2.3.4"));
    }

    #[test]
    fn 数字でない区切りや5個以上の区切りは受けない() {
        assert_eq!(数字だけの版を取り出す("1.x.0"), None);
        assert_eq!(数字だけの版を取り出す("1.2.3.4.5"), None);
        assert_eq!(数字だけの版を取り出す(""), None);
        assert_eq!(数字だけの版を取り出す("1..2"), None);
    }

    #[test]
    fn ワークスペースの版は検証を通り文字列を保つ() {
        let 版 = エディターの版::try_ワークスペースの版();
        assert_eq!(版.ok().map(|版| 版.文字列()), Some(env!("CARGO_PKG_VERSION")));
    }
}
