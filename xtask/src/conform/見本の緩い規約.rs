//! @purpose 見本に当てる緩い規約の出どころ。外す区画と外す検査をここだけが持ち、各検査は `見本の区画::当てるか` に自分の種類を名乗って見本を外す。
//! @see .claude/規約/コード/共通.md の「見本に当てる緩い規約」

#[path = "見本の緩い規約/見本から外す検査kind.rs"]
mod 見本から外す検査kind;

use std::path::{Path, PathBuf};

pub(crate) use 見本から外す検査kind::見本から外す検査Kind;

/// @explain 見本のコードを置く区画。この区画の下の Rust のファイルと、区画と同じ名前のモジュールのファイルが見本のコードである。
pub(crate) struct 見本の区画 {
    リポジトリのルートからの相対: &'static str,
}

pub(crate) const ゲームのルールの見本の区画: 見本の区画 = 見本の区画 { リポジトリのルートからの相対: "crates/blitz_game_rules/src/見本" };

impl 見本の区画 {
    /// @purpose 見本を外す検査は、自分がどの種類かを名乗って問う。名乗りを種類の列挙に限るのは、外す所と表示の一覧を同じ列挙から出すためである。
    pub(crate) fn 当てるか(&self, パス: &Path, _検査: 見本から外す検査Kind) -> bool {
        !self.含むか(パス)
    }

    pub(crate) fn 含むか(&self, パス: &Path) -> bool {
        let 区画 = Path::new(self.リポジトリのルートからの相対);
        パス.extension().is_some_and(|拡張子| 拡張子 == "rs") && (パス == 区画.with_extension("rs") || パス.starts_with(区画))
    }

    /// @explain 走査したファイルのうち見本のコードの件数と、外す検査の名前を、外す検査の一覧から組んで表示する。
    pub(crate) fn print外した件数(&self, ファイル一覧: &[PathBuf], 検査list: &[見本から外す検査Kind]) {
        let 件数 = ファイル一覧.iter().filter(|パス| self.含むか(パス)).count();
        let 名前list: Vec<&str> = 検査list.iter().map(|検査| 検査.表示名()).collect();
        println!("[xtask] 見本のRustファイル{件数}件を、{}の対象から外す", 名前list.join("・"));
    }
}
