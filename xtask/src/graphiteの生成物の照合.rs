//! @explain @purpose @external @see `cargo xtask graphite-check` の入口。Graphiteの宣言を持つパッケージごとに `cargo graphite generate --check` を走らせ、
//! 生成物の本文が宣言から生成し直した結果と一致すること(手編集されていないこと)と、宣言の消えた生成物が残っていないことを確かめる(Issue #187)。
//! `cargo xtask conform` は生成物を見出しで見分けて検査から外すだけであり、本文の一致は確かめない。その穴をこの段が埋める。
//!
//! 照合の前に2つを確かめる。1つは、conform が生成物と認めたファイルを持つパッケージが、照合の対象(依存の節に graphite を持つ `crates` の直下のパッケージ)に
//! 全部入っていること(`xtask/src/graphiteの生成物の照合/生成物を持つパッケージ.rs`)。もう1つは、入れた生成器が Cargo.lock の固定した graphite のコミットから
//! 作られていること(`xtask/src/graphiteの生成物の照合/生成器のバージョンのファイル.rs`)。生成器はこのリポジトリの外の道具(`cargo install` で入れる `cargo-graphite`)であり、
//! 入っていないとき・別のコミットから入れたとき・パスから入れたときは、Cargo.lock の版を `--rev` に含む入れ直しのコマンドを表示して失敗で終わる。
//! 対象が0件で生成物も無いなら、照合するものが無いことを表示して成功で終わる。パッケージはリポジトリの中のパスの宣言から組み立てた絶対パスで探し、
//! conform の走査が持つリポジトリの根からの相対の表記と突き合わせるときだけ、相対の表記へ写す。

use std::path::PathBuf;
use std::process::{Command, ExitCode};

use blitz_file::絶対ディレクトリパス;

use crate::conform::走査した原文の一覧::走査した原文List;
use crate::リポジトリのパス::{リポジトリの中のパス, リポジトリの中の木を組み立てる};
use crate::型の分量::try_走査対象の原文を集める;
use graphiteに依存するパッケージ::Graphiteに依存するパッケージ;
use 照合の失敗::Graphiteの生成物の照合Error;
use 生成器のバージョンのファイル::入れた生成器の確認;
use 生成物を持つパッケージ::生成物を持つパッケージList;

#[path = "graphiteの生成物の照合/graphiteに依存するパッケージ.rs"]
mod graphiteに依存するパッケージ;
#[path = "graphiteの生成物の照合/graphiteへの依存.rs"]
pub(crate) mod graphiteへの依存;
#[path = "graphiteの生成物の照合/照合の失敗.rs"]
mod 照合の失敗;
#[path = "graphiteの生成物の照合/生成器のバージョン.rs"]
pub(crate) mod 生成器のバージョン;
#[path = "graphiteの生成物の照合/生成器のバージョンのファイル.rs"]
mod 生成器のバージョンのファイル;
#[path = "graphiteの生成物の照合/生成物を持つパッケージ.rs"]
pub(crate) mod 生成物を持つパッケージ;

pub fn 生成物を宣言から生成し直した結果と照合する() -> ExitCode {
    match Graphiteの生成物の照合::try_リポジトリから組む().and_then(|照合| 照合.check全部のパッケージ()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(失敗) => {
            eprintln!("[xtask] graphite-check: {失敗}");
            ExitCode::FAILURE
        }
    }
}

/// @explain Graphiteの宣言を持つパッケージを探し、生成器で照合する係。リポジトリの中の木と、入れた生成器のバージョンの確かめを保持する。
struct Graphiteの生成物の照合 {
    リポジトリ: リポジトリの中のパス,
    入れた生成器: 入れた生成器の確認,
}

impl Graphiteの生成物の照合 {
    fn try_リポジトリから組む() -> Result<Self, Graphiteの生成物の照合Error> {
        let リポジトリ = リポジトリの中の木を組み立てる();
        let 入れた生成器 = 入れた生成器の確認::try_リポジトリと環境から組む(&リポジトリ)?;
        Ok(Self { リポジトリ, 入れた生成器 })
    }

    fn check全部のパッケージ(&self) -> Result<(), Graphiteの生成物の照合Error> {
        let パッケージ一覧 = Graphiteに依存するパッケージ::try_クレートフォルダーから集める(&self.リポジトリ)?;
        let 原文一覧 = try_走査対象の原文を集める(&self.リポジトリ).map_err(|破れ| Graphiteの生成物の照合Error::原文を読めなかった { 破れ: 破れ.to_string() })?;
        let 生成物を持つ = 生成物を持つパッケージList::from原文一覧(&走査した原文List::new(原文一覧));
        println!(
            "[xtask] graphite-check: Graphiteに依存するパッケージ{}件を照合する(Graphiteの生成物を持つパッケージは{}件)",
            パッケージ一覧.len(),
            生成物を持つ.件数()
        );
        let 対象の表記一覧: Vec<PathBuf> = パッケージ一覧.iter().map(|パッケージ| パッケージ.表記().to_path_buf()).collect();
        let 対象に無い = 生成物を持つ.照合の対象に無いパッケージ一覧(&対象の表記一覧);
        if !対象に無い.is_empty() {
            return Err(Graphiteの生成物の照合Error::生成物を持つパッケージが照合の対象に無い { パッケージ一覧: 対象に無い });
        }
        if パッケージ一覧.is_empty() {
            return Ok(());
        }
        self.入れた生成器.check固定のバージョン()?;
        for パッケージ in &パッケージ一覧 {
            self.checkパッケージ1つ(パッケージ.ディレクトリ())?;
        }
        println!("[xtask] graphite-check: 成功(照合したパッケージ{}件)", パッケージ一覧.len());
        Ok(())
    }

    // @explain パッケージフォルダーで生成器の照合を1回走らせる。
    fn checkパッケージ1つ(&self, パッケージ: &絶対ディレクトリパス) -> Result<(), Graphiteの生成物の照合Error> {
        println!("[xtask] graphite-check: {パッケージ} で cargo graphite generate --check を実行");
        let 終了状態 = Command::new("cargo")
            .args(["graphite", "generate", "--check"])
            .current_dir(パッケージ.外部の道具へ渡すパス())
            .status()
            .map_err(|誤り| Graphiteの生成物の照合Error::コマンドを起動できなかった {
                コマンド: "cargo graphite generate --check",
                誤り,
            })?;
        if !終了状態.success() {
            return Err(Graphiteの生成物の照合Error::生成物が宣言と一致しない {
                パッケージ: パッケージ.to_string(), 終了状態
            });
        }
        Ok(())
    }
}
