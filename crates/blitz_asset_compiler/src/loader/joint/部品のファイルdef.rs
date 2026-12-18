//! @purpose 部品のglTFのファイル: カタログへ積む部品1件を指す役割つきのパス。担当するのは、そのファイルを開いて部品定義を作ることと、
//! ファイル名から部品idを作ることである。
//!
//! 裸のパスでなく役割の型で受けるのは、この関数が受け取れるのが部品1件の.glbか.gltfだけであり、
//! 出力先や格納先のパスを渡しても裸の`&Path`では型が通るためである。
//!
//! この型が在るおかげで、カタログを組む側は`gltf`の型に一度も触れずに済む。glTFをどう読むかはローダーの内側に閉じる。

use blitz_assembly::{部品ID, 部品の境界箱, 部品定義};
use blitz_file::絶対ファイルパス;

use super::super::document;
use super::super::メッシュの境界箱def::メッシュの境界箱;
use super::error::部品の読み取りError;
use super::部品の接合点の読み取り;

pub struct 部品のglTFのファイル {
    ファイル: 絶対ファイルパス,
}

impl 部品のglTFのファイル {
    pub fn new(ファイル: &絶対ファイルパス) -> Self {
        Self { ファイル: ファイル.clone() }
    }

    /// @explain 拡張子を落としたファイル名を部品IDにする。宣言表を持たずにカタログを組めるようにするためである。
    pub fn try_to部品id(&self) -> Result<部品ID, 部品の読み取りError> {
        let 幹 = self
            .ファイル
            .外部の道具へ渡すパス()
            .file_stem()
            .and_then(|幹| 幹.to_str())
            .ok_or_else(|| 部品の読み取りError::ファイル名から部品IDを作れない { パス: self.ファイル.to_string() })?;
        Ok(部品ID::try_new(幹)?)
    }

    /// @contract 1件でも読めない接合点があれば型付きエラーで返す。カタログを組む側が半端な接合点の列を受け取ると、
    /// 対の相手の検査が「読めなかった宣言のぶんだけ相手が足りない」という別の破れに化ける。
    pub fn try_部品定義を読み取る(&self) -> Result<部品定義, 部品の読み取りError> {
        let gltf = document::try_gltfを開く(&self.ファイル).map_err(|エラー| 部品の読み取りError::ファイルを開けない(エラー.to_string()))?;
        let 読み取り = 部品の接合点の読み取り::try_先頭メッシュのノードから読み取る(&gltf.document)?;
        Ok(部品定義::try_new(読み取り.try_全件の接合点()?)?)
    }

    /// @explain 部品が占める軸平行の箱を、アクセサが宣言する頂点位置の最小と最大から読む。バッファ実体は読まない。
    /// 配置の計算には要らず、組み上げた部品が親と接しているかを見る検査だけが使う。
    pub fn try_境界箱を読み取る(&self) -> Result<部品の境界箱, 部品の読み取りError> {
        let gltf = document::try_gltfを開く(&self.ファイル).map_err(|エラー| 部品の読み取りError::ファイルを開けない(エラー.to_string()))?;
        let メッシュ = gltf.document.meshes().next().ok_or(部品の読み取りError::メッシュが1つも無い)?;
        let 箱 = メッシュの境界箱::try_メッシュのアクセサの宣言から読む(&メッシュ).map_err(|_理由| 部品の読み取りError::境界箱を読めない)?;
        Ok(部品の境界箱::try_from最小と最大(箱.最小の成分(), 箱.最大の成分())?)
    }
}
