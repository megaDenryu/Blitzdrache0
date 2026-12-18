//! @purpose @see glTFのmaterial indexを材質スロットIDへ正規化する工程。受け取るのは読み込んだGltfと焼く対象のメッシュ列、返すのはスロットの語彙と材質集合である。
//! glTFの番号をそのまま実行時形式へ持ち込まないのは、その番号が入力境界だけのものであり、焼いた後は使われないglTFの配列順に依存するためである。
//! 番号はプリミティブの出現順に0から振る。焼く対象のメッシュ列だけを走査するため、使わないメッシュのマテリアルを材質集合へ混ぜない。
//! 参照: `_doc/設計/マルチマテリアルと材質境界.md`「入力契約と実行時形式(scene v4)」

use std::path::PathBuf;

use blitz_engine::{マテリアルデータ, 材質スロットID, 材質スロット割当, 材質集合};

use super::document::読み込んだGltf;
use super::material;
use crate::error::ソースのglTFのreadError;
use crate::テクスチャの格納::テクスチャ格納の方式;

/// @explain スロット番号順に並んだglTFのmaterial index。宣言なし(既定マテリアル)は`None`として区別する。
pub(super) struct 材質スロット語彙 {
    番号一覧: Vec<Option<usize>>,
}

pub(super) struct 材質スロットの解決結果 {
    pub(super) 語彙: 材質スロット語彙,
    pub(super) 材質集合: 材質集合,
    pub(super) 参照ファイル一覧: Vec<PathBuf>,
}

impl 材質スロット語彙 {
    pub(super) fn fromメッシュ列(メッシュ列: &[gltf::Mesh<'_>]) -> Self {
        let mut 番号一覧: Vec<Option<usize>> = Vec::new();
        for メッシュ in メッシュ列 {
            for プリミティブ in メッシュ.primitives() {
                let 番号 = プリミティブ.material().index();
                if !番号一覧.contains(&番号) {
                    番号一覧.push(番号);
                }
            }
        }
        Self { 番号一覧 }
    }

    /// @contract 語彙に無いマテリアルを参照するプリミティブは、語彙を作った走査に含まれていなかったことを意味する。
    pub(super) fn スロットを参照する(&self, プリミティブ: &gltf::Primitive<'_>) -> Option<材質スロットID> {
        let 番号 = プリミティブ.material().index();
        let 位置 = self.番号一覧.iter().position(|登録済み| *登録済み == 番号)?;
        u32::try_from(位置).ok().map(材質スロットID::new)
    }
}

/// @explain スロットごとに材質を1回だけ読む。同じマテリアルを参照するプリミティブが何件あってもテクスチャの復号は1回である。
pub(super) fn try_解決する<'gltf>(gltf: &読み込んだGltf, メッシュ列: impl Iterator<Item = gltf::Mesh<'gltf>>, 格納の方式: テクスチャ格納の方式) -> Result<材質スロットの解決結果, ソースのglTFのreadError> {
    let メッシュ一覧: Vec<gltf::Mesh<'gltf>> = メッシュ列.collect();
    let 語彙 = 材質スロット語彙::fromメッシュ列(&メッシュ一覧);
    let mut 割当一覧: Vec<材質スロット割当> = Vec::new();
    let mut 参照ファイル一覧 = Vec::new();
    for メッシュ in &メッシュ一覧 {
        for プリミティブ in メッシュ.primitives() {
            let スロット = 語彙.スロットを参照する(&プリミティブ).ok_or(ソースのglTFのreadError::材質スロット未登録)?;
            if 割当一覧.iter().any(|割当| 割当.スロット == スロット) {
                continue;
            }
            let (金属粗さの材質, マテリアル参照ファイル一覧) = material::try_gltfからマテリアルを作る(gltf, &プリミティブ, 格納の方式)?;
            参照ファイル一覧.extend(マテリアル参照ファイル一覧);
            割当一覧.push(材質スロット割当 {
                スロット,
                マテリアル: マテリアルデータ::金属粗さPBR(金属粗さの材質),
            });
        }
    }
    Ok(材質スロットの解決結果 {
        語彙,
        材質集合: 材質集合::try_new(割当一覧)?,
        参照ファイル一覧,
    })
}
