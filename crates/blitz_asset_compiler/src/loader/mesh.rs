//! @explain メッシュ内の全プリミティブを頂点ずらし量付きで連結する(判断37)。
//! 個々のプリミティブからの抽出は`primitive`に委ねる。スキンを持つメッシュは
//! ジョイント/ウェイトも同じ頂点順で連結する(判断42)。

#[path = "mesh/attribute_resolve.rs"]
mod attribute_resolve;
#[path = "mesh/primitive.rs"]
mod primitive;
#[path = "mesh/スキンの頂点.rs"]
mod スキンの頂点;
#[path = "mesh/ベクトルの演算.rs"]
mod ベクトルの演算;
#[path = "mesh/接線を埋める.rs"]
pub(crate) mod 接線を埋める;
#[path = "mesh/法線を埋める.rs"]
pub(crate) mod 法線を埋める;

use blitz_engine::{メッシュデータ, メッシュプリミティブ};

use crate::error::{ソースのglTFのreadError, ソースのglTFの値の確認Error};

use super::document::読み込んだGltf;
use super::skin::関節添字の対応;
use super::材質スロット::材質スロット語彙;

/// @explain 全プリミティブの頂点・インデックスを、後続プリミティブのインデックスへ先行プリミティブの頂点数ぶんのずらし量を
/// 加算しながら連結する。同じ走査でプリミティブごとのインデックス区間と材質スロットIDを記録し、材質の境界を残す。
/// 頂点基準を常に0にするのは、ずらし量をインデックスの値へ焼き込んだ後だからである。
/// `関節添字の対応`が`Some`のときのみスキン頂点属性も併せて連結する。
/// NORMAL/TANGENT欠如の計算充填(判断46)は連結後の全体に対して1回だけ行う。
pub(super) fn try_gltfからメッシュデータを作る(
    gltf: &読み込んだGltf, メッシュ: &gltf::Mesh<'_>, 関節添字の対応: Option<&関節添字の対応>, 語彙: &材質スロット語彙
) -> Result<メッシュデータ, ソースのglTFのreadError> {
    let mut 未確定頂点一覧 = Vec::new();
    let mut インデックス一覧 = Vec::new();
    let mut スキン頂点属性一覧 = 関節添字の対応.map(|_| Vec::new());
    let mut プリミティブ列 = Vec::new();

    for プリミティブ in メッシュ.primitives() {
        let 材質スロット = 語彙.スロットを参照する(&プリミティブ).ok_or(ソースのglTFのreadError::材質スロット未登録)?;
        let プリミティブデータ = primitive::try_プリミティブから取り出す(gltf, &プリミティブ)?;
        let 頂点ずらし量 = u32::try_from(未確定頂点一覧.len()).map_err(|原因| ソースのglTFの値の確認Error::頂点数がu32に収まらない {
            頂点数: 未確定頂点一覧.len(), 原因
        })?;
        let インデックス開始 = インデックス一覧.len();
        インデックス一覧.extend(プリミティブデータ.インデックス一覧.into_iter().map(|添字| 添字 + 頂点ずらし量));
        プリミティブ列.push(メッシュプリミティブ {
            インデックス開始,
            インデックス数: インデックス一覧.len() - インデックス開始,
            頂点基準: 0,
            材質スロット,
        });

        if let (Some(関節添字の対応), Some(格納先)) = (関節添字の対応, スキン頂点属性一覧.as_mut()) {
            let 属性一覧 = スキンの頂点::try_プリミティブのスキン属性を取り出す(gltf, &プリミティブ, 関節添字の対応, プリミティブデータ.頂点一覧.len())?;
            格納先.extend(属性一覧);
        }

        未確定頂点一覧.extend(プリミティブデータ.頂点一覧);
    }

    let 頂点一覧 = attribute_resolve::try_頂点属性を確定する(未確定頂点一覧, &インデックス一覧)?;

    Ok(メッシュデータ {
        頂点一覧,
        インデックス一覧,
        スキン頂点属性一覧,
        プリミティブ列,
    })
}
