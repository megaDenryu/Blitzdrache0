//! 提示側の資源の生成後に走る資源生成に必要な借用値をまとめる。

use crate::cloth_material::布素材;
use crate::particle_material::粒子素材;
use crate::render_scene_material::描画シーン素材;
use crate::renderer::presentation::提示;
use crate::renderer::レンダラーの生成条件;
use crate::shader_bundle::シェーダー束;
use crate::skin_mesh::スキンメッシュ素材;
use crate::vulkan::gpu_environment::GPU環境;

/// 提示側の資源の生成後に走る資源生成に必要な借用値の束。
///
/// `生成条件`は見え方から決まる7つの値を1つの値のまま持ち、資源を組む工程がそれぞれ要る値をメソッドで読む。
/// 7つをばらして持たないのは、空中遠近合成の有無のように1つの値から決まる選択を、この束の中で別の写しに分けないためである。
/// 自動露出の設定はポスト処理を組む構成でだけ資源になり、局所可視性の描画設定と時間再構成の描画設定は方式に関わらず資源を作る。
pub(in crate::renderer::generate) struct 生成要求<'a> {
    pub(in crate::renderer::generate) 環境: &'a GPU環境,
    pub(in crate::renderer::generate) 提示: &'a 提示,
    pub(in crate::renderer::generate) シェーダー: &'a シェーダー束,
    pub(in crate::renderer::generate) 描画シーン: &'a 描画シーン素材,
    pub(in crate::renderer::generate) スキン: Option<&'a スキンメッシュ素材>,
    pub(in crate::renderer::generate) 布: Option<&'a 布素材>,
    pub(in crate::renderer::generate) 粒子素材: Option<&'a 粒子素材>,
    pub(in crate::renderer::generate) 生成条件: レンダラーの生成条件,
    pub(in crate::renderer::generate) タイムスタンプ対応か: bool,
    pub(in crate::renderer::generate) タイムスタンプ周期ns: f32,
}
