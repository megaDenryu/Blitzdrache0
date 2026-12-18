//! @explain @purpose @external @contract 入れた生成器の確認とは、Cargo.lock と cargo が入れた道具の記録の2つのファイルの場所を保持し、それを読んで、入れた生成器が Cargo.lock の固定した
//! graphite のコミットから作られているかを確かめる係のことである。本文の読み方と比べ方は `xtask/src/graphiteの生成物の照合/生成器のバージョン.rs` が持ち、ここはファイルを読む境界だけを持つ。
//! cargo フォルダーは環境変数 `CARGO_HOME` を、無ければ利用者のホームの `.cargo` を使う(cargo 自身と同じ決め方である)。環境変数を読むのはここだけである。
//! 注意: この確かめ方には3つの限界がある。cargo の内部ファイル `.crates.toml` を読むため、cargo がその書式を変えると読めなくなる。
//! `CARGO_INSTALL_ROOT` で別の場所へ入れた生成器は記録が見つからず、食い違いとして落ちる。実際に走る実行ファイルそのものは確かめていない。
//! 前の2つは正しい生成器を落とす向きに働く。3つ目は、cargo を通さずに実行ファイルを置き換えた場合に限り、記録と違う生成器を通しうる。

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::照合の失敗::Graphiteの生成物の照合Error;
use super::生成器のバージョン::Graphiteの固定バージョン;
use crate::リポジトリのパス::リポジトリの中のパス;

blitz_file::パスの木! {
    /// @explain cargo が入れた道具を置く cargo フォルダーの中身。
    Cargoフォルダーのパス {
        /// @explain cargo が入れた道具の出どころを書き残すファイル。
        入れた道具の記録: ファイル = ".crates.toml",
    }
}

blitz_file::パスの木! {
    /// @explain 利用者のホームの中で、cargo が既定フォルダーにするもの。
    利用者のホームのパス {
        /// @explain 環境変数 `CARGO_HOME` が無いときの cargo フォルダー。
        cargoフォルダー: ディレクトリ(Cargoフォルダーのパス) = ".cargo",
    }
}

pub(super) struct 入れた生成器の確認 {
    依存のバージョンを固定したファイル: 絶対ファイルパス,
    入れた道具の記録: 絶対ファイルパス,
}

impl 入れた生成器の確認 {
    pub(super) fn try_リポジトリと環境から組む(リポジトリ: &リポジトリの中のパス) -> Result<Self, Graphiteの生成物の照合Error> {
        let ホームのcargoフォルダー = || {
            let ホーム = 絶対ディレクトリパス::try_from環境変数("USERPROFILE").or_else(|_| 絶対ディレクトリパス::try_from環境変数("HOME")).ok()?;
            Some(利用者のホームのパス::ルートから組み立てる(ホーム).cargoフォルダー().clone())
        };
        let cargoフォルダー = 絶対ディレクトリパス::try_from環境変数("CARGO_HOME")
            .ok()
            .map(Cargoフォルダーのパス::ルートから組み立てる)
            .or_else(ホームのcargoフォルダー)
            .ok_or(Graphiteの生成物の照合Error::Cargoフォルダーが分からない)?;
        Ok(Self {
            依存のバージョンを固定したファイル: リポジトリ.依存のバージョンを固定したファイル().clone(),
            入れた道具の記録: cargoフォルダー.入れた道具の記録().clone(),
        })
    }

    // @explain Cargo.lock の固定のバージョンと、cargo が入れた生成器の記録の出どころを照らす。記録のファイルが無いことは、生成器が1つも入っていないことと同じに扱う。
    pub(super) fn check固定のバージョン(&self) -> Result<(), Graphiteの生成物の照合Error> {
        let 本文 = self.依存のバージョンを固定したファイル.try_read文字列().map_err(|誤り| Graphiteの生成物の照合Error::ファイルを読めなかった {
            パス: self.依存のバージョンを固定したファイル.to_string(),
            誤り,
        })?;
        let 固定のバージョン = Graphiteの固定バージョン::依存のバージョンを固定したファイルの本文から読む(&本文).ok_or(Graphiteの生成物の照合Error::固定のバージョンが無い)?;
        let 記録 = match self.入れた道具の記録.try_read文字列() {
            Ok(記録) => 記録,
            Err(誤り) if 誤り.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(誤り) => {
                return Err(Graphiteの生成物の照合Error::ファイルを読めなかった {
                    パス: self.入れた道具の記録.to_string(), 誤り
                });
            }
        };
        固定のバージョン.check入れた生成器(&記録).map_err(|食い違い| Graphiteの生成物の照合Error::生成器のバージョンが固定のバージョンと食い違う {
            食い違い,
            入れるコマンド: 固定のバージョン.生成器を入れるコマンド(),
        })
    }
}
