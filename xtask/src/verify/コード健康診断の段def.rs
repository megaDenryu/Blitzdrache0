//! @explain @purpose @contract @see コード健康診断の段とは、コード健康診断の標準列を構成する1つの手順のことである。段は名前と走らせ方を持ち、実行係は段の列を順に走らせるだけである。
//!
//! 走らせ方は2種類ある。1つは xtask 自身の実行ファイルへ段の名前を渡す走らせ方であり、もう1つは cargo へ引数を渡す走らせ方である。
//! conform を関数の呼び出しでなく子プロセスとして走らせるのは、出力もほかの段と同じ経路でログへ入れるためである。
//! 段が落ちたときの行に出る名前は、読む側との契約である。参照: `.claude/リポジトリ固有の事情/区切りの健康診断.md` の表 `["ログの行"]`

use std::process::Command;

use super::コード健康診断の実行error::コード健康診断の実行Error;
use crate::conform::検査対象の絞りdef::変えたファイルだけを指定する引数;
use crate::ブラウザ側の取り揃え::ブラウザ側def::ブラウザ側;
use crate::リポジトリのパス::{リポジトリのルート, リポジトリの中の木を組み立てる};

const 書式の確認の引数: &[&str] = &["fmt", "--all", "--check"];
/// @purpose 型を生成するクレートの機能 `typescript`。入れないと `cfg_attr` の中の derive と型の本文を出す実行ファイルを静的解析とテストが見ない。
const 型を生成する機能: &str = "editor_server/typescript,blitz_editor_web_core/typescript,blitz_story_editing_web/typescript,blitz_spec_editing_web/typescript,blitz_person_editing_web/typescript";
/// @purpose @explain @coupled エディターの機能 `試遊`(共有DLLと読み込み器への依存を開く)と、ゲームのDLLの機能 `editor`(エディターの画面へ状態を見せる処理)。静的解析の2段にだけ足して、機能の下のコードも見る。テストの段に足すと、テストのたびに共有DLLを組む。 正本は、ルートの `Cargo.toml` の `[workspace.metadata."試遊のビルド"]` の宣言である。`cargo xtask playtest-build` は宣言から組むパッケージを読み、この定数は宣言のエディターとゲームのDLLのパッケージ名を写している。宣言を変えたらこの定数を合わせる(合わせ忘れると clippy が「パッケージが無い」で落ちて知らせる)。
const 試遊の機能: &str = "blitz_editor/試遊,blitz_game_rules_dll/editor";
/// @purpose @external 目録を書き出す実行ファイルの機能 `editor`。付けないと実行ファイルを組まない(`required-features`)ので、静的解析の2段にだけ足して中身を見る。
const 目録の書き出しの機能: &str = "blitz_game_catalog_export/editor";
// @purpose @explain 静的解析の2段の引数を組む。2段は rustc へ渡す末尾の指定だけが違うので、共通の引数をここ1か所に書き、段ごとの指定を末尾へ足す。機能を片方の段にだけ足す取りこぼしを無くすためである。
macro_rules! 静的解析の引数を組む {
    ($($段ごとの指定:literal),*) => {
        &["clippy", "--all-targets", "--keep-going", "--features", 型を生成する機能, "--features", 試遊の機能, "--features", 目録の書き出しの機能, "--", "-D", "warnings", $($段ごとの指定),*]
    };
}
const 静的解析の引数: &[&str] = 静的解析の引数を組む!();
const 静的解析で未使用の宣言を許す引数: &[&str] = 静的解析の引数を組む!("-A", "dead_code");
const テストの実行の引数: &[&str] = &["test", "--workspace", "--no-fail-fast", "--features", 型を生成する機能];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum コード健康診断の段 {
    規約検査,
    足場テストの検査,
    設計の検証,
    Graphiteの生成物の照合,
    ブラウザ側の型の書き出し,
    ブラウザ側の取り揃え,
    ブラウザ側の型検査,
    ブラウザ側のlint,
    ソースアセットの取り揃え,
    書式の確認,
    静的解析で未使用の宣言も数える,
    静的解析で未使用の宣言を許す,
    テストの実行,
}

enum 段の走らせ方 {
    自分の実行ファイル(&'static str),
    Cargoで走らせる段(&'static str, &'static [&'static str]),
    /// @explain `editor_browser` で `npm run <スクリプト>` を走らせる。段の名前と、npm のスクリプトの名前。
    ブラウザ側のnpmスクリプトで走らせる段(&'static str, &'static str),
}

impl コード健康診断の段 {
    fn 走らせ方(self) -> 段の走らせ方 {
        match self {
            Self::規約検査 => 段の走らせ方::自分の実行ファイル("conform"),
            Self::足場テストの検査 => 段の走らせ方::自分の実行ファイル("scaffold-check"),
            Self::設計の検証 => 段の走らせ方::自分の実行ファイル("design-verify"),
            Self::Graphiteの生成物の照合 => 段の走らせ方::自分の実行ファイル("graphite-check"),
            Self::ブラウザ側の型の書き出し => 段の走らせ方::自分の実行ファイル("browser-contract-export"),
            Self::ブラウザ側の取り揃え => 段の走らせ方::自分の実行ファイル("browser-supply"),
            Self::ブラウザ側の型検査 => 段の走らせ方::ブラウザ側のnpmスクリプトで走らせる段("browser-type-check", "type-check"),
            Self::ブラウザ側のlint => 段の走らせ方::ブラウザ側のnpmスクリプトで走らせる段("browser-lint", "lint"),
            Self::ソースアセットの取り揃え => 段の走らせ方::自分の実行ファイル("supply-source-assets"),
            Self::書式の確認 => 段の走らせ方::Cargoで走らせる段("fmt", 書式の確認の引数),
            Self::静的解析で未使用の宣言も数える => 段の走らせ方::Cargoで走らせる段("clippy", 静的解析の引数),
            Self::静的解析で未使用の宣言を許す => 段の走らせ方::Cargoで走らせる段("clippy", 静的解析で未使用の宣言を許す引数),
            Self::テストの実行 => 段の走らせ方::Cargoで走らせる段("test", テストの実行の引数),
        }
    }

    /// @purpose @explain @contract この段が前提にする段。前提の段が落ちたら、この段は走らせず飛ばす。作られたファイルを見る段や、コンパイルが通ったことを前提にする段が、前提の段の失敗と同じ理由で落ちて誤りを連鎖させないためである。
    /// この関数が返す段は、段の列の中でこの段より前に置く。
    pub fn 前提の段(self) -> &'static [コード健康診断の段] {
        match self {
            Self::ブラウザ側の型検査 | Self::ブラウザ側のlint => &[Self::ブラウザ側の型の書き出し, Self::ブラウザ側の取り揃え],
            Self::テストの実行 => &[Self::ソースアセットの取り揃え],
            Self::規約検査 | Self::足場テストの検査 | Self::設計の検証 | Self::Graphiteの生成物の照合 | Self::ブラウザ側の型の書き出し => &[],
            Self::ブラウザ側の取り揃え | Self::ソースアセットの取り揃え | Self::書式の確認 => &[],
            Self::静的解析で未使用の宣言も数える | Self::静的解析で未使用の宣言を許す => &[],
        }
    }

    /// @explain @contract 段の列を回し始める前に裏で走らせ始めてよい段。時間のかかる静的解析の段で、前提の段を持たないものだけである。前提の段を持つ段は、前提の結果を待つので裏で走らせない。
    pub fn 裏で走らせてよい(self) -> bool {
        matches!(self, Self::静的解析で未使用の宣言も数える | Self::静的解析で未使用の宣言を許す) && self.前提の段().is_empty()
    }

    /// @explain 段が落ちたときの行に出す名前。
    pub fn 名前(self) -> &'static str {
        match self.走らせ方() {
            段の走らせ方::自分の実行ファイル(名前) | 段の走らせ方::Cargoで走らせる段(名前, _) | 段の走らせ方::ブラウザ側のnpmスクリプトで走らせる段(名前, _) => 名前,
        }
    }

    /// @explain 段を走らせる前の行に出す表記。
    pub fn 実行の表示(self) -> String {
        match self.走らせ方() {
            段の走らせ方::自分の実行ファイル(名前) => 名前.to_string(),
            段の走らせ方::Cargoで走らせる段(名前, _) => format!("cargo {名前}"),
            段の走らせ方::ブラウザ側のnpmスクリプトで走らせる段(_, スクリプト) => format!("npm run {スクリプト} (editor_browser)"),
        }
    }

    /// @explain @contract 規約検査の段だけが、変えたファイルの参照を受けて `--changed-since <参照>` を足す。ほかの段は参照を使わない。
    pub fn try_命令を作る(self, 変えたファイルの参照: Option<&str>) -> Result<Command, コード健康診断の実行Error> {
        match self.走らせ方() {
            段の走らせ方::自分の実行ファイル(名前) => {
                let 自分の実行ファイル = std::env::current_exe().map_err(コード健康診断の実行Error::自分の実行ファイルの場所を読めなかった)?;
                let mut 命令 = Command::new(自分の実行ファイル);
                命令.arg(名前);
                if let (Self::規約検査, Some(参照)) = (self, 変えたファイルの参照) {
                    命令.args([変えたファイルだけを指定する引数, 参照]);
                }
                Ok(命令)
            }
            段の走らせ方::Cargoで走らせる段(_, 引数) => {
                let mut 命令 = Command::new("cargo");
                命令.args(引数);
                Ok(命令)
            }
            段の走らせ方::ブラウザ側のnpmスクリプトで走らせる段(_, スクリプト) => {
                let パッケージ = リポジトリの中の木を組み立てる().ブラウザのパッケージ().clone();
                Ok(ブラウザ側::from宣言したパッケージ(リポジトリのルート(), パッケージ).スクリプトの命令を作る(スクリプト))
            }
        }
    }
}
