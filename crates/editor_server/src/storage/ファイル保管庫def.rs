//! @explain @see `プロジェクト保管庫`のファイル実装。`<プロジェクトフォルダー>/editor_data/`配下へ、
//! 構造化データはJSON(整形済み)、格子は生バイナリ(.f32raw/.u8raw)で保存する
//! (参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断2」)。
//! 実処理は、資源ごとの保管係(大域世界・チャンク・マテリアル台帳・楽曲。触るパスだけを私有で持つ部分構造)へ委譲する。

#[path = "ファイル保管庫def/chunk.rs"]
mod chunk;
#[path = "ファイル保管庫def/jsonの入出力.rs"]
mod jsonの入出力;
#[path = "ファイル保管庫def/music.rs"]
mod music;
#[path = "ファイル保管庫def/world.rs"]
mod world;
#[path = "ファイル保管庫def/マテリアル台帳def.rs"]
mod マテリアル台帳def;
#[path = "ファイル保管庫def/編集データディレクトリdef.rs"]
mod 編集データディレクトリdef;

use chunk::チャンクの保管係;
use music::楽曲の保管係;
use world::大域世界の保管係;
use マテリアル台帳def::マテリアル台帳の保管係;
use 編集データディレクトリdef::編集データディレクトリ;
pub use 編集データディレクトリdef::{チャンクのパス, プロジェクトの中のパス};

use crate::resource::{チャンクの高さ編集, チャンク座標, チャンク構造, マザーハイトマップ, マテリアル台帳, 地表材質の重み, 大域世界構造, 楽曲, 楽曲ID};
use crate::storage::{プロジェクト保管庫, 保存要求Error, 正本ファイルのreadError};
use crate::プロジェクトフォルダーdef::プロジェクトフォルダー;

/// @proof @explain @contract ファイル保管庫とは、`プロジェクト保管庫`をプロジェクトフォルダー配下のファイルへ読み書きする
/// 実装のことである。保持するのは資源ごとの保管係4つであり、各係は自分が触るパスだけを私有で持つ。
/// 各資源のファイル名の文字列は`編集データディレクトリdef`のパスの宣言だけが知る。
#[derive(Clone)]
pub struct ファイル保管庫 {
    大域世界: 大域世界の保管係,
    チャンク: チャンクの保管係,
    マテリアル台帳: マテリアル台帳の保管係,
    楽曲: 楽曲の保管係,
}

impl ファイル保管庫 {
    pub fn new(プロジェクトフォルダー: &プロジェクトフォルダー) -> Self {
        let 編集データディレクトリ = 編集データディレクトリ::new(プロジェクトフォルダー);
        Self {
            大域世界: 大域世界の保管係::new(&編集データディレクトリ),
            チャンク: チャンクの保管係::new(&編集データディレクトリ),
            マテリアル台帳: マテリアル台帳の保管係::new(&編集データディレクトリ),
            楽曲: 楽曲の保管係::new(&編集データディレクトリ),
        }
    }
}

impl プロジェクト保管庫 for ファイル保管庫 {
    fn try_大域世界の構造を読む(&self) -> Result<Option<大域世界構造>, 正本ファイルのreadError> {
        self.大域世界.try_構造を読む()
    }

    fn try_大域世界の構造を検証して保存する(&self, データ: 大域世界構造) -> Result<(), 保存要求Error> {
        self.大域世界.try_構造を検証して保存する(データ)
    }

    fn try_大域世界の高さ格子を読む(&self) -> Result<Option<Vec<u8>>, 正本ファイルのreadError> {
        self.大域世界.try_高さ格子を読む()
    }

    fn try_大域世界の高さ格子を検証して保存する(&self, 格子: マザーハイトマップ) -> Result<(), 保存要求Error> {
        self.大域世界.try_高さ格子を検証して保存する(格子)
    }

    fn try_チャンクの構造を読む(&self, 座標: チャンク座標) -> Result<Option<チャンク構造>, 正本ファイルのreadError> {
        self.チャンク.try_構造を読む(座標)
    }

    fn try_チャンクの構造を検証して保存する(&self, 座標: チャンク座標, データ: チャンク構造) -> Result<(), 保存要求Error> {
        self.チャンク.try_構造を検証して保存する(座標, データ)
    }

    fn try_チャンクの高さ格子を読む(&self, 座標: チャンク座標) -> Result<Option<Vec<u8>>, 正本ファイルのreadError> {
        self.チャンク.try_高さ格子を読む(座標)
    }

    fn try_チャンクの高さ格子を検証して保存する(&self, 座標: チャンク座標, 格子: チャンクの高さ編集) -> Result<(), 保存要求Error> {
        self.チャンク.try_高さ格子を検証して保存する(座標, 格子)
    }

    fn try_チャンクの材質重みを読む(&self, 座標: チャンク座標) -> Result<Option<Vec<u8>>, 正本ファイルのreadError> {
        self.チャンク.try_材質重みを読む(座標)
    }

    fn try_チャンクの材質重みを検証して保存する(&self, 座標: チャンク座標, 重み: 地表材質の重み) -> Result<(), 保存要求Error> {
        self.チャンク.try_材質重みを検証して保存する(座標, 重み)
    }

    fn try_マテリアル台帳を読む(&self) -> Result<Option<マテリアル台帳>, 正本ファイルのreadError> {
        self.マテリアル台帳.try_読む()
    }

    fn try_マテリアル台帳を検証して保存する(&self, データ: マテリアル台帳) -> Result<(), 保存要求Error> {
        self.マテリアル台帳.try_検証して保存する(データ)
    }

    fn try_楽曲の一覧を読む(&self) -> Result<Vec<楽曲ID>, 正本ファイルのreadError> {
        self.楽曲.try_楽曲の一覧を読む()
    }

    fn try_楽曲を読む(&self, 名乗り: &楽曲ID) -> Result<Option<楽曲>, 正本ファイルのreadError> {
        self.楽曲.try_楽曲を読む(名乗り)
    }

    fn try_楽曲を検証して保存する(&self, データ: 楽曲) -> Result<(), 保存要求Error> {
        self.楽曲.try_楽曲を検証して保存する(データ)
    }
}
