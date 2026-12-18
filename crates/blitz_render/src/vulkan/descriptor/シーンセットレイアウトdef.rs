//! @explain @purpose @contract @see scene系パイプライン族が守るセット番号の契約を、実物のディスクリプタセットレイアウトとして所有する型。
//! set0がビューとパス、set1がジオメトリと可視、set2が材質、set3が照明問い合わせであり、この列を
//! パイプラインレイアウトの宣言としてこの型が提供する(参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「束縛頻度による4セット」)。
//! シーンを差し替えても同じレイアウトを使い続けるため、束の生成より上でこの型を持つ。
//!
//! 材質テクスチャ表を読む固定サンプラーと、その表の要素数もこの型が持つ。固定サンプラーはそれを宣言したレイアウトより
//! 長生きしなければならず、要素数はレイアウトの一部であるため、所有者を分けると破棄順と一致の前提が散らばる。
//! `照明束縛`が持つのは照明問い合わせのセットが宣言した選択肢であり、資源を結ぶ側がこの値から結ぶ先を決める。
//! 生成の局面は`create`、レイアウトからセットを取り出す局面は`allocate`にある。

#[path = "シーンセットレイアウトdef/allocate.rs"]
mod allocate;
#[path = "シーンセットレイアウトdef/create.rs"]
mod create;

use ash::vk;

use crate::vulkan::texture::材質テクスチャ表のサンプラー::材質テクスチャ表のサンプラー;
use crate::vulkan::パイプライン台帳::照明束縛レイアウト;
use crate::vulkan::材質資源表::テクスチャ表レイアウト容量;

pub(crate) struct シーンセットレイアウト {
    材質サンプラー: 材質テクスチャ表のサンプラー,
    材質テクスチャ表容量: テクスチャ表レイアウト容量,
    照明束縛: 照明束縛レイアウト, // 照明問い合わせのセットが宣言した選択肢
    ビューとパス: vk::DescriptorSetLayout,
    ジオメトリ: vk::DescriptorSetLayout,
    材質: vk::DescriptorSetLayout,
    照明問い合わせ: vk::DescriptorSetLayout,
    空のレイアウト: vk::DescriptorSetLayout,
}

impl シーンセットレイアウト {
    pub(crate) fn 照明束縛(&self) -> 照明束縛レイアウト {
        self.照明束縛
    }

    pub(crate) fn ビューとパス(&self) -> vk::DescriptorSetLayout {
        self.ビューとパス
    }

    pub(crate) fn ジオメトリ(&self) -> vk::DescriptorSetLayout {
        self.ジオメトリ
    }

    pub(crate) fn 材質テクスチャ表容量(&self) -> テクスチャ表レイアウト容量 {
        self.材質テクスチャ表容量
    }

    pub(crate) fn シーンの並び(&self) -> [vk::DescriptorSetLayout; 4] {
        [self.ビューとパス, self.ジオメトリ, self.材質, self.照明問い合わせ]
    }

    /// @explain シャドウの命令を積む工程のパイプラインが宣言する2セット。材質も照明問い合わせも読まないため持たない。
    pub(crate) fn シャドウの並び(&self) -> [vk::DescriptorSetLayout; 2] {
        [self.ビューとパス, self.ジオメトリ]
    }

    /// @explain 布の描画が宣言する4セットのレイアウト配列。読むのはビューとパス・照明問い合わせの2つだけであり、間の2つは空のレイアウトで埋める。
    pub(crate) fn 布描画のセットレイアウト配列(&self) -> [vk::DescriptorSetLayout; 4] {
        [self.ビューとパス, self.空のレイアウト, self.空のレイアウト, self.照明問い合わせ]
    }

    /// @contract 注意: このレイアウトから割り当てたセットを持つディスクリプタプールをすべて破棄した後に呼ぶ。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        for handle in [self.空のレイアウト, self.照明問い合わせ, self.材質, self.ジオメトリ, self.ビューとパス] {
            // @safety 安全性: 各ハンドルはSelfが唯一の所有者であり、破棄時点でGPU側の使用完了を呼び出し元が保証する。
            unsafe { device.destroy_descriptor_set_layout(handle, None) };
        }
        self.材質サンプラー.破棄する(device);
    }
}
