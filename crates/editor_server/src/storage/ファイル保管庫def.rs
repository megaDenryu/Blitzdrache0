//! `プロジェクト保管庫`のファイル実装。`<プロジェクトルート>/editor_data/`配下へ、
//! 構造化データはJSON(整形済み)、格子は生バイナリ(.f32raw/.u8raw)で保存する
//! (参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断2」)。
//! 実処理は`world`・`chunk`(触れるパスが互いに独立な私有モジュール)へ委譲する。

#[path = "ファイル保管庫def/chunk.rs"]
mod chunk;
#[path = "ファイル保管庫def/編集データディレクトリdef.rs"]
mod 編集データディレクトリdef;
#[path = "ファイル保管庫def/jsonの入出力.rs"]
mod jsonの入出力;
#[path = "ファイル保管庫def/マテリアル台帳def.rs"]
mod マテリアル台帳def;
#[path = "ファイル保管庫def/music.rs"]
mod music;
#[path = "ファイル保管庫def/world.rs"]
mod world;

use 編集データディレクトリdef::編集データディレクトリ;
pub use 編集データディレクトリdef::{チャンクのパス, プロジェクトの中のパス};

use crate::プロジェクトのルート::プロジェクトルート;
use crate::resource::{チャンクの高さ編集, チャンク座標, チャンク構造, マザーハイトマップ, マテリアル台帳, 地表材質の重み, 大域世界構造, 楽曲, 楽曲ID};
use crate::storage::{プロジェクト保管庫, 保存要求Error, 読み込みError};

/// ファイル保管庫とは、`プロジェクト保管庫`をプロジェクトルート配下のファイルへ読み書きする
/// 実装のことである。保持するのは編集データディレクトリという役割を持つパスの型1つだけであり、
/// 各資源のファイル名の文字列は`data_directory`のパスの宣言だけが知る。
#[derive(Clone)]
pub struct ファイル保管庫 {
    編集データディレクトリ: 編集データディレクトリ,
}

impl ファイル保管庫 {
    pub fn new(プロジェクトルート: &プロジェクトルート) -> Self {
        Self {
            編集データディレクトリ: 編集データディレクトリ::new(プロジェクトルート),
        }
    }
}

impl プロジェクト保管庫 for ファイル保管庫 {
    fn try_大域世界の構造を読む(&self) -> Result<Option<大域世界構造>, 読み込みError> {
        world::try_構造を読む(&self.編集データディレクトリ)
    }

    fn try_大域世界の構造を検証して保存する(&self, データ: 大域世界構造) -> Result<(), 保存要求Error> {
        world::try_構造を検証して保存する(&self.編集データディレクトリ, データ)
    }

    fn try_大域世界の高さ格子を読む(&self) -> Result<Option<Vec<u8>>, 読み込みError> {
        world::try_高さ格子を読む(&self.編集データディレクトリ)
    }

    fn try_大域世界の高さ格子を検証して保存する(&self, 格子: マザーハイトマップ) -> Result<(), 保存要求Error> {
        world::try_高さ格子を検証して保存する(&self.編集データディレクトリ, 格子)
    }

    fn try_チャンクの構造を読む(&self, 座標: チャンク座標) -> Result<Option<チャンク構造>, 読み込みError> {
        chunk::try_構造を読む(&self.編集データディレクトリ, 座標)
    }

    fn try_チャンクの構造を検証して保存する(&self, 座標: チャンク座標, データ: チャンク構造) -> Result<(), 保存要求Error> {
        chunk::try_構造を検証して保存する(&self.編集データディレクトリ, 座標, データ)
    }

    fn try_チャンクの高さ格子を読む(&self, 座標: チャンク座標) -> Result<Option<Vec<u8>>, 読み込みError> {
        chunk::try_高さ格子を読む(&self.編集データディレクトリ, 座標)
    }

    fn try_チャンクの高さ格子を検証して保存する(&self, 座標: チャンク座標, 格子: チャンクの高さ編集) -> Result<(), 保存要求Error> {
        chunk::try_高さ格子を検証して保存する(&self.編集データディレクトリ, 座標, 格子)
    }

    fn try_チャンクの材質重みを読む(&self, 座標: チャンク座標) -> Result<Option<Vec<u8>>, 読み込みError> {
        chunk::try_材質重みを読む(&self.編集データディレクトリ, 座標)
    }

    fn try_チャンクの材質重みを検証して保存する(&self, 座標: チャンク座標, 重み: 地表材質の重み) -> Result<(), 保存要求Error> {
        chunk::try_材質重みを検証して保存する(&self.編集データディレクトリ, 座標, 重み)
    }

    fn try_マテリアル台帳を読む(&self) -> Result<Option<マテリアル台帳>, 読み込みError> {
        マテリアル台帳def::try_読む(&self.編集データディレクトリ)
    }

    fn try_マテリアル台帳を検証して保存する(&self, データ: マテリアル台帳) -> Result<(), 保存要求Error> {
        マテリアル台帳def::try_検証して保存する(&self.編集データディレクトリ, データ)
    }

    fn try_楽曲の一覧を読む(&self) -> Result<Vec<楽曲ID>, 読み込みError> {
        music::try_楽曲の一覧を読む(&self.編集データディレクトリ)
    }

    fn try_楽曲を読む(&self, 名乗り: &楽曲ID) -> Result<Option<楽曲>, 読み込みError> {
        music::try_楽曲を読む(&self.編集データディレクトリ, 名乗り)
    }

    fn try_楽曲を検証して保存する(&self, データ: 楽曲) -> Result<(), 保存要求Error> {
        music::try_楽曲を検証して保存する(&self.編集データディレクトリ, データ)
    }
}
