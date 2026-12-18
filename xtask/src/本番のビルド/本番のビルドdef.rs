//! @explain @see 本番のビルド: 配布するゲームのビルドと、配るエディターのビルドの2つ。
//!
//! 本番のビルドを組むコマンド(計測用のリリースのビルドと `cargo xtask installer`)は、パッケージの選択と機能の指定をこの型から作る。
//! どちらの本番のビルドも、ターゲットを指定せず(組む機械が動く三つ組で組み)、機能を指定しない。ターゲットか機能を足すときは、このファイルの引数の組み立てに足す。
//! 組む手順(rustc の指定の環境変数を外す・組む・組んだ実行ファイルを選ぶ)は `本番のビルドの構築.rs` の `try_リリースで構築する` に閉じる。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.5

use crate::conform::依存の白リスト::ゲームの実行ファイルのクレート名;
use crate::インストーラーの組み立て::パッケージ名def::パッケージ名;

/// @explain @coupled 配るエディターの実行ファイルのクレートの名前(仮の名前。裁定待ちの語)。cargo は実行ファイルにパッケージ名と同じ名前を付ける。名前の正本はここの1か所である。
const エディターの実行ファイルのクレート名: パッケージ名 = パッケージ名::from定数("blitz_editor");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 本番のビルド {
    配布するゲーム,
    配るエディター,
}

impl 本番のビルド {
    /// @explain 報告とエラーの文言に使うビルドの名前。
    pub const fn 名前(self) -> &'static str {
        match self {
            Self::配布するゲーム => "配布するゲームのビルド",
            Self::配るエディター => "配るエディターのビルド",
        }
    }

    /// @explain @coupled 組むパッケージ。ゲームは依存の白リストの台帳が名指すゲームの実行ファイルのクレート、エディターは配る実行ファイルのクレートである。
    pub(crate) const fn パッケージ名(self) -> パッケージ名 {
        match self {
            Self::配布するゲーム => パッケージ名::from定数(ゲームの実行ファイルのクレート名()),
            Self::配るエディター => エディターの実行ファイルのクレート名,
        }
    }

    /// @contract 組むときに指定する機能。どちらの本番のビルドも、機能を指定しない。
    const fn 機能の指定(self) -> &'static [&'static str] {
        match self {
            Self::配布するゲーム | Self::配るエディター => &[],
        }
    }

    /// @explain 本番のビルドを組む `cargo build` の引数。
    pub(super) fn リリースのビルドの引数(self) -> Vec<String> {
        let mut 引数list = vec![String::from("build"), String::from("--release"), String::from("--package"), self.パッケージ名().to_string()];
        let 機能 = self.機能の指定();
        if !機能.is_empty() {
            引数list.push(String::from("--features"));
            引数list.push(機能.join(","));
        }
        引数list
    }
}
