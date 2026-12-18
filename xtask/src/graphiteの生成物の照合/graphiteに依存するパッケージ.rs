//! @explain Graphiteに依存するパッケージ: クレートフォルダーの直下のパッケージのうち、パッケージ宣言が graphite へ依存するもの1つ。
//! 生成器を起こす場所の絶対パスと、conform の走査が持つリポジトリのルートからの相対の表記を対で持つ。
//! 集める工程が受け取るのはリポジトリの中の木、返すのはパッケージの名前の順の並びである。

use std::path::{Path, PathBuf};

use blitz_file::{ディレクトリの中の項目, 絶対ディレクトリパス};

use super::graphiteへの依存::graphiteに依存するか;
use super::照合の失敗::Graphiteの生成物の照合Error;
use crate::ファイルの走査;
use crate::リポジトリのパス::{パッケージのパス, リポジトリの中のパス};

pub(super) struct Graphiteに依存するパッケージ {
    パッケージ: パッケージのパス,
    表記: PathBuf, // リポジトリのルートからの相対
}

impl Graphiteに依存するパッケージ {
    /// @explain クレートフォルダーの直下を並べ、パッケージ宣言を読めて graphite へ依存するものを集める。宣言の無いディレクトリは飛ばす。
    pub(super) fn try_クレートフォルダーから集める(リポジトリ: &リポジトリの中のパス) -> Result<Vec<Self>, Graphiteの生成物の照合Error> {
        let クレートフォルダー = リポジトリ.クレートフォルダー().このディレクトリ();
        let 項目一覧 = クレートフォルダー.try_中身を並べる().map_err(|誤り| Graphiteの生成物の照合Error::ファイルを読めなかった {
            パス: クレートフォルダー.to_string(), 誤り
        })?;
        let mut 一覧 = Vec::new();
        for 項目 in 項目一覧 {
            let ディレクトリの中の項目::ディレクトリ(ディレクトリ) = 項目 else {
                continue;
            };
            let パッケージ = パッケージのパス::ルートから組み立てる(ディレクトリ);
            let Ok(マニフェスト) = パッケージ.パッケージ宣言().try_read文字列() else {
                continue;
            };
            if graphiteに依存するか(&マニフェスト) {
                let 表記 = ファイルの走査::リポジトリの中のファイルの相対のパス(リポジトリ, パッケージ.パッケージ宣言()).parent().map(Path::to_path_buf).unwrap_or_default();
                一覧.push(Self { パッケージ, 表記 });
            }
        }
        Ok(一覧)
    }

    /// @explain 生成器を起こすパッケージのディレクトリ。
    pub(super) fn ディレクトリ(&self) -> &絶対ディレクトリパス {
        self.パッケージ.このディレクトリ()
    }

    /// @explain conform の走査と突き合わせる、リポジトリのルートからの相対の表記。
    pub(super) fn 表記(&self) -> &Path {
        &self.表記
    }
}
