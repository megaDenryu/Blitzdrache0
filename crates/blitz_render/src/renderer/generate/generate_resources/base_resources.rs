//! 後続段(コマンド同期・追加・ポスト・シミュレーション)が依存する基礎資源の生成。
//! シャドウマップ・転送環境・フレームシェーダー定数の共有資源を作り、描画束を1つも持たないシーン描画資源と、
//! 材質を1件も持たず世代もまだ公開していない材質資源表を添える。描画束は生成の後で呼び出し側が通常の追加で載せる。

mod shared;

use crate::error::レンダラーError;
use crate::renderer::scene_draw_resources::シーン描画資源;
use crate::vulkan;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::{シーンセットレイアウト, 共有ディスクリプタセット};
use crate::vulkan::gpu_environment::GPU環境;
use crate::vulkan::material_table::{テクスチャ表レイアウト容量, 材質資源表};

pub(super) struct 基礎資源 {
    pub(super) 影の資源: vulkan::shadow_resources::影の資源の組,
    pub(super) 転送環境: vulkan::transfer::転送実行環境,
    pub(super) シェーダー定数: vulkan::uniform::フレームシェーダー定数,
    pub(super) セットレイアウト: シーンセットレイアウト,
    pub(super) 共有ディスクリプタ: 共有ディスクリプタセット,
    pub(super) 照明問い合わせ: vulkan::lighting_query::照明問い合わせ資源束,
    pub(super) シーン描画資源: シーン描画資源,
    pub(super) 材質資源表: vulkan::material_table::材質資源表,
}

/// 生成の順は、表容量 → 共有資源(セットレイアウトを含む) → 束を持たないシーン描画資源と材質資源表、である。
/// 材質資源表は最初の世代をここで公開しない。最初の描画の先頭で、それまでに追加した束の材質から1つだけ作る
/// (空の世代を先に公開すると、生成の直後に束を追加した起動で新旧2つの世代が同時に生きる。参照: `材質資源表`)。
pub(super) fn try_基礎資源を組み立てる(
    環境: &GPU環境, 確保係: &GPU資源の確保係<'_>, 影の一辺: crate::cascade::影の一辺解像度, 照明束縛: crate::vulkan::pipeline_ledger::照明束縛レイアウト
) -> Result<基礎資源, レンダラーError> {
    let 表容量 = テクスチャ表レイアウト容量::try_起動時に決める(環境.ディスクリプタ索引上限())?;
    let 共有 = shared::create::try_共有資源を確保する(確保係, 環境.queue(), 環境.キューファミリ添字(), 表容量, 影の一辺, 照明束縛)?;
    Ok(基礎資源 {
        影の資源: 共有.影の資源,
        転送環境: 共有.転送,
        シェーダー定数: 共有.シェーダー定数,
        セットレイアウト: 共有.セットレイアウト,
        共有ディスクリプタ: 共有.共有ディスクリプタ,
        照明問い合わせ: 共有.照明問い合わせ,
        シーン描画資源: シーン描画資源::new(),
        材質資源表: 材質資源表::材質を持たずに生成する(表容量),
    })
}
