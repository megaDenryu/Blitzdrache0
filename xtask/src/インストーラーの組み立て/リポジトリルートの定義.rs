//! リポジトリルート: インストーラーの材料(クレートの宣言・インストーラーの定義・ライセンス表示の設定)を読む木の根。
//!
//! 絶対パスで持つのは、ISCC.exe が相対パスを定義ファイルの置き場から解くためである。作業ディレクトリから解く cargo と食い違わないよう、
//! 渡すパスはすべてこの根から組んだ絶対パスにし、cargo はすべてこの根で起動する。
//! 前提: ここから組むパスは、組み立てのときに読む材料の場所である。インストールした実行ファイルはこのパスを知らない(判断9)。

use std::path::{Path, PathBuf};
use std::process::Command;

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てのエラー;
use super::パスの置き換えの定義::{パスの置き換え, 置き換え後の表記};
use super::パッケージ名の定義::パッケージ名;
use crate::conform::cargo_toml_parse::パッケージ宣言のファイル名;

/// クレートが並ぶ置き場の名前。リポジトリルートの直下にある。
const クレートの置き場の名前: &str = "crates";
/// インストーラーの定義とライセンス表示の設定を置く場所の名前。リポジトリルートの直下にある。
const インストーラーの材料の置き場の名前: &str = "installer";

pub(super) struct リポジトリルート(PathBuf);

impl リポジトリルート {
    /// xtask のパッケージの1つ上がリポジトリルートである。
    pub(super) fn xtaskの置き場から求める() -> Result<Self, インストーラーの組み立てのエラー> {
        let 相対を含む = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        std::path::absolute(相対を含む).map(Self).map_err(|誤り| インストーラーの組み立てのエラー::リポジトリルートを求められなかった { 誤り })
    }

    /// クレートが並ぶ置き場。ワークスペースのクレートの宣言とエディターの実行ファイルのクレートを探すのに使う。
    pub(super) fn クレートの置き場(&self) -> PathBuf {
        self.0.join(クレートの置き場の名前)
    }

    /// クレートの置き場の下の、名前1つのクレートのパッケージの宣言。
    pub(super) fn クレートのマニフェストのパス(&self, クレート名: &パッケージ名) -> PathBuf {
        self.クレートの置き場().join(Path::new(クレート名)).join(パッケージ宣言のファイル名)
    }

    pub(super) fn インストーラーの材料の置き場(&self) -> PathBuf {
        self.0.join(インストーラーの材料の置き場の名前)
    }

    /// 相対のパスをこの根からの絶対パスにする。絶対のパスはそのまま返す。cargo を根で起動するため、cargo が解く場所と同じになる。
    pub(super) fn 根からの絶対パスにする(&self, パス: PathBuf) -> PathBuf {
        if パス.is_absolute() { パス } else { self.0.join(パス) }
    }

    /// 作業ディレクトリをこの根にした cargo の起動の命令。引数は呼び出し側が足す。
    pub(super) fn 根で起動するcargoの命令(&self) -> Command {
        let mut 命令 = Command::new("cargo");
        命令.current_dir(&self.0);
        命令
    }

    /// この根そのものを置き換える指定。
    pub(super) fn 根の置き換え(&self) -> パスの置き換え {
        パスの置き換え::生成する(self.0.clone(), 置き換え後の表記::リポジトリルート)
    }

    /// この根の1つ上のフォルダを置き換える指定。根がドライブそのものでなければ在る。
    pub(super) fn 一つ上のフォルダの置き換え(&self) -> Option<パスの置き換え> {
        self.0.parent().map(|上| パスの置き換え::生成する(上.to_path_buf(), 置き換え後の表記::リポジトリの一つ上のフォルダ))
    }

    /// 試験が、一時フォルダや架空の絶対パスを根として使うための作り方。
    #[cfg(test)]
    pub(super) fn 試験のために絶対パスから作る(パス: PathBuf) -> Self {
        Self(パス)
    }
}
