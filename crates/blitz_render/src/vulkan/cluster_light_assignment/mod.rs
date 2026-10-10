//! クラスタ格子のセルへ局所光を割り当てる選別の資源の所有者。持つのはコンピュートパイプラインと、
//! 生成側のセットと、そのセットが結んだバッファのハンドルの写しである。
//!
//! 格子と光添字列のバッファ自体は照明問い合わせ資源束が所有する。書く側でなく読む側(画素段のセット)が
//! 資源の寿命を持つのは、その2本がフレームスロットごとの照明問い合わせ資源であり、同じスロットの寿命と
//! 書き換えの規律をヘッダやレコード列と共有するためである。
//!
//! 全世界がこの選別を通る。局所光が0件の世界も件数0のセルだけを持つ格子を作り、照明束縛レイアウトの選択肢も
//! パイプラインキーの成分も増やさない
//! (参照: `_doc/設計/クラスタ多光源と点光源の影.md`「判断f」)。

mod descriptor;
mod input;
mod pipeline;
mod view_rows;

pub(crate) use input::クラスタ選別の描画入力;

use ash::vk;

use crate::clustered_lighting::クラスタ格子の分割数;
use crate::compute_shader::コンピュートシェーダー;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::照明問い合わせのバッファ組;
use crate::vulkan::tracked_device::GPUデバイス;

/// 1つの班が受け持つセルの数。`shaders/cluster_light_assignment.slang`の`clusterAssignmentThreadsPerGroup`と一致させる。
const 班1つが受け持つセル数: u32 = 64;

/// 1つのフレームスロットが束縛するものと、そのスロットが書く2本のハンドル。
struct クラスタ選別のスロット束縛 {
    セット: vk::DescriptorSet,
    格子: vk::Buffer,
    光添字列: vk::Buffer,
}

pub(crate) struct クラスタ選別の資源 {
    ディスクリプタ: descriptor::クラスタ選別のディスクリプタ,
    パイプライン: pipeline::クラスタ選別のパイプライン,
    スロットごとの束縛: Vec<クラスタ選別のスロット束縛>,
}

impl クラスタ選別の資源 {
    /// 呼び出しタイミング: レンダラー生成時の1回だけ。照明問い合わせ資源束が組み上がった後に呼ぶ。
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, シェーダー: &コンピュートシェーダー, バッファ組一覧: &[照明問い合わせのバッファ組]) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let ディスクリプタ = descriptor::クラスタ選別のディスクリプタ::try_new(device, バッファ組一覧)?;
        let パイプライン = match pipeline::クラスタ選別のパイプライン::try_new(確保係, ディスクリプタ.レイアウトのハンドル(), シェーダー) {
            Ok(値) => 値,
            Err(誤り) => {
                ディスクリプタ.破棄する(device);
                return Err(誤り);
            }
        };
        let スロットごとの束縛 = バッファ組一覧
            .iter()
            .enumerate()
            .map(|(添字, 組)| クラスタ選別のスロット束縛 {
                セット: ディスクリプタ.スロットのセットのハンドル(添字),
                格子: 組.クラスタ格子,
                光添字列: 組.クラスタ光添字列,
            })
            .collect();
        Ok(Self {
            ディスクリプタ,
            パイプライン,
            スロットごとの束縛,
        })
    }

    /// 前提: レンダラー全体の破棄順は renderer/destroy.rs が持ち、この一式はその1段として呼ばれる(GPU待機済み)。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.パイプライン.破棄する(device);
        self.ディスクリプタ.破棄する(device);
    }
}

/// 積む班の数。セルの総数を1班のセル数で割った切り上げである。
fn calc積む班の数() -> u32 {
    クラスタ格子の分割数::仮置きの分割数を返す().セルの総数().div_ceil(班1つが受け持つセル数)
}
