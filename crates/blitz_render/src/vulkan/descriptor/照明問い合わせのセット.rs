//! @explain @purpose @see @coupled @contract set3(照明問い合わせのセット)のレイアウトと、そこへ資源を結ぶ操作の入口。触れるのはシャドウマップの比較サンプラー(binding0)・
//! ヘッダの定数バッファ(binding1)・方向光レコード列(binding2)・局所光レコード列(binding3)の4つと、両方の契約が持つ
//! 局所可視度の画像(binding7、`局所可視度の束縛def`が担う)とクラスタ格子の2本(binding8と9、`クラスタ格子の束縛`が担う)と
//! 点光源の影の立方体配列(binding10、`点光源の影の束縛def`が担う)、
//! 遠方環境の選択肢だけが持つ3つ(binding4から6、`distant_environment`が担う)である。
//! 同じセットへ置くのは、どれも寿命がフレーム×ビューであり、直接光と直接影が同じ問い合わせ契約に属するためである
//! (参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「照明問い合わせ資源のGPU境界」)。番号の正本は`shaders/lighting_query.slang`の宣言である。
//! 割り当て済みのセットへ現物を書き込む型は`照明問い合わせのセットの書き込み先def`が持つ。呼ばれるのが生成時とスワップチェーン再構築の直後だけであり、
//! レイアウトを決める局面と呼ばれる頻度が違うためである。

#[path = "照明問い合わせのセット/pool.rs"]
mod pool;
#[path = "照明問い合わせのセット/クラスタ格子の束縛.rs"]
pub(crate) mod クラスタ格子の束縛;
#[path = "照明問い合わせのセット/局所可視度の束縛def.rs"]
pub(crate) mod 局所可視度の束縛def;
#[path = "照明問い合わせのセット/点光源の影の束縛def.rs"]
pub(crate) mod 点光源の影の束縛def;
#[path = "照明問い合わせのセット/照明問い合わせのセットの書き込み先def.rs"]
mod 照明問い合わせのセットの書き込み先def;
#[path = "照明問い合わせのセット/照明問い合わせのバッファ組def.rs"]
mod 照明問い合わせのバッファ組def;
#[path = "照明問い合わせのセット/照明問い合わせの割り当て済みセットdef.rs"]
mod 照明問い合わせの割り当て済みセットdef;
#[path = "照明問い合わせのセット/遠方環境の束縛.rs"]
pub(crate) mod 遠方環境の束縛;

use ash::vk;

pub(crate) use pool::照明問い合わせのディスクリプタプール;
pub(crate) use 照明問い合わせのセットの書き込み先def::照明問い合わせのセットの書き込み先;
pub(crate) use 照明問い合わせのバッファ組def::照明問い合わせのバッファ組;
pub(crate) use 照明問い合わせの割り当て済みセットdef::照明問い合わせの割り当て済みセット;

use crate::error::レンダラーError;
use crate::vulkan::descriptor::束縛番号;
use crate::vulkan::パイプライン台帳::照明束縛レイアウト;

pub(crate) const シャドウマップの束縛番号: 束縛番号 = 束縛番号::new(0);
pub(crate) const ヘッダの束縛番号: 束縛番号 = 束縛番号::new(1);
pub(crate) const 方向光列の束縛番号: 束縛番号 = 束縛番号::new(2);
pub(crate) const 局所光列の束縛番号: 束縛番号 = 束縛番号::new(3);

/// @explain @purpose 束縛レイアウトの選択肢ごとに宣言する束縛の列を変える。定数近似の選択肢へ未使用のダミー束縛を強制しない。
pub(super) fn try_レイアウトを生成する(device: &ash::Device, 束縛レイアウト: 照明束縛レイアウト) -> Result<vk::DescriptorSetLayout, レンダラーError> {
    let mut 束縛一覧 = vec![
        画素段の束縛(シャドウマップの束縛番号, vk::DescriptorType::COMBINED_IMAGE_SAMPLER),
        画素段の束縛(ヘッダの束縛番号, vk::DescriptorType::UNIFORM_BUFFER),
        画素段の束縛(方向光列の束縛番号, vk::DescriptorType::STORAGE_BUFFER),
        画素段の束縛(局所光列の束縛番号, vk::DescriptorType::STORAGE_BUFFER),
    ];
    if 束縛レイアウト.遠方環境の画像を結ぶか() {
        束縛一覧.extend(遠方環境の束縛::束縛一覧());
    }
    束縛一覧.push(局所可視度の束縛def::局所可視度の束縛());
    束縛一覧.extend(クラスタ格子の束縛::束縛一覧());
    束縛一覧.push(点光源の影の束縛def::点光源の影の束縛());
    let create_info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&束縛一覧);
    // @safety 安全性: deviceは生成済みで有効。create_infoは本関数内で構築した値のみを参照する。
    Ok(unsafe { device.create_descriptor_set_layout(&create_info, None)? })
}

fn 画素段の束縛(番号: 束縛番号, 種別: vk::DescriptorType) -> vk::DescriptorSetLayoutBinding<'static> {
    vk::DescriptorSetLayoutBinding::default()
        .binding(番号.gpu境界値())
        .descriptor_type(種別)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::FRAGMENT)
}
