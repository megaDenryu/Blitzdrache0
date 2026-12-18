//! @external @purpose インストーラーに書く版。Inno Setup の VersionInfoVersion(実行ファイルの版の情報)は数字とピリオドだけを受けるため、
//! 版の文字列(`0.2.0-beta.1` のような先行版を含みうる)から数字だけのバージョンを別に取り出す。

use super::インストーラーの組み立てerror::インストーラーの組み立てError;

/// @external 数字だけのバージョンが持てる、ピリオドで区切った数字の個数の範囲。VersionInfoVersion は4個までを受ける。
const 数字の個数の範囲: std::ops::RangeInclusive<usize> = 1..=4;

/// @proof @coupled エディターのバージョンとは、ワークスペースの版(ルートの Cargo.toml の [workspace.package] version)の文字列と、そこから取り出した数字だけのバージョンの組のことである。
/// 作る関数は検証を通った版だけを返すため、数字だけのバージョンを取り出せない版はこの型の値にならない。
/// 前提: エディターの実行ファイルのクレートは xtask と同じくワークスペースの版を継ぐ。
pub(crate) struct エディターのバージョン {
    文字列: &'static str,
    数字だけのバージョン: &'static str,
}

impl エディターのバージョン {
    /// @coupled xtask の版はワークスペースの版を継ぐため、xtask を組んだときの版がエディターのバージョンである。
    pub(crate) fn try_ワークスペースの版() -> Result<Self, インストーラーの組み立てError> {
        Self::try_from版の文字列(env!("CARGO_PKG_VERSION"))
    }

    /// @explain 先行版の印(`-` 以降)とビルドの印(`+` 以降)を除いた部分が、数字だけの区切りを1個から4個並べた形かを確かめて作る。
    pub(crate) fn try_from版の文字列(文字列: &'static str) -> Result<Self, インストーラーの組み立てError> {
        let 数字の部分 = 文字列.split(['-', '+']).next().unwrap_or_default();
        let 区切りの一覧: Vec<&str> = 数字の部分.split('.').collect();
        let 数字だけか = 区切りの一覧.iter().all(|区切り| !区切り.is_empty() && 区切り.bytes().all(|文字| 文字.is_ascii_digit()));
        if 数字だけか && 数字の個数の範囲.contains(&区切りの一覧.len()) {
            Ok(Self {
                文字列, 数字だけのバージョン: 数字の部分
            })
        } else {
            Err(インストーラーの組み立てError::数字だけのバージョンを取り出せない { 版: 文字列 })
        }
    }

    /// @explain 版の文字列そのもの。インストーラーのファイル名と「アプリと機能」に出る版に使う。
    pub(crate) fn 文字列(&self) -> &'static str {
        self.文字列
    }

    /// @explain 数字とピリオドだけの版。VersionInfoVersion に渡す。
    pub(crate) fn 数字だけのバージョン(&self) -> &'static str {
        self.数字だけのバージョン
    }
}
