//! @explain 取り込みのコマンドの生成Error: 取り込んだ中間の形から、プレハブのコマンドを組めなかった理由。F2 は、文をそのまま利用者へ出す。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{取り込んだメッシュの生成Error, 取り込んだ形の積み重ねの生成Error, 画像の復号Error};
use blitz_prefab_editing_core::プレハブのコマンドの確認Error;

use crate::シーンの取り込みError;

/// @explain @contract 取り込みのコマンドの生成Errorとは、glTF のシーンからプレハブのコマンドを組めなかった理由のことである。コマンドを当てる前に断るので、プレハブは変わらない。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 取り込みのコマンドの生成Error {
    #[error(transparent)]
    シーン(#[from] シーンの取り込みError),
    /// @explain @contract プレハブが持つ画像と足す画像の合計が、1つのモデルが持てる画像の数の上限を超える。画像は復号する前に断る。
    #[error("画像が多すぎる: プレハブの画像{今の数}枚に、取り込む画像{足す数}枚を足すと、上限の{上限}枚を超える")]
    画像が多すぎる {
        今の数: usize,
        足す数: usize,
        上限: usize,
    },
    /// @external 画像を復号できない(PNG でも JPEG でもない・寸法が範囲の外・壊れている)。
    #[error("画像「{画像名}」を取り込めない: {理由}")]
    画像を復号できない {
        画像名: String,
        理由: 画像の復号Error,
    },
    /// @contract 形の頂点の番号か面の番号が、32ビットで数えられる上限を超える。
    #[error("形「{形名}」の頂点の数が、頂点の番号(32ビット)で表せる上限を超える")]
    頂点の番号が数えられる数を超える {
        形名: String,
    },
    /// @contract 形のメッシュが、取り込んだメッシュの不変条件(頂点の数の上限を含む)を破っている。
    #[error("形「{形名}」を取り込めない: {理由}")]
    取り込んだメッシュを作れない {
        形名: String,
        理由: 取り込んだメッシュの生成Error,
    },
    /// @contract 形の UV の列か材質の列の長さが、メッシュと合わない。
    #[error("形「{形名}」の層を積めない: {理由}")]
    形の層を積めない {
        形名: String,
        理由: 取り込んだ形の積み重ねの生成Error,
    },
    /// @contract 識別子を連番で当てると、32ビットで表せる上限を超える。
    #[error("{種類}の識別子が上限に達しており、これ以上発行できない")]
    識別子を発行しきれない {
        種類: &'static str,
    },
    /// @contract 組んだコマンドが、プレハブの確認を通らなかった(ノードの数と深さの上限・足す先の親・識別子の連番を含む)。
    #[error(transparent)]
    プレハブの確認(#[from] プレハブのコマンドの確認Error),
}

impl M不変Data for 取り込みのコマンドの生成Error {}
impl MValueObject for 取り込みのコマンドの生成Error {}
