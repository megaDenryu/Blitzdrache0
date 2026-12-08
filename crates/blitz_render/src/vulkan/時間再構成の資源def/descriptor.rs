//! 時間再構成の画素段が読む資源を束ねたセットレイアウトと、履歴の読み側ごとに1つずつのセットである。
//!
//! セットを履歴の枚数だけ持つのは、読む履歴が交互に切り替わるためである。1つのセットを毎フレーム書き換える形は採れない。進行中フレームが2枚あり、GPUがまだ前のフレームのセットを読んでいる間に書き換えることになる。
//! 束縛の列は今のフレームの色・履歴の色と奥行き・動きベクトル・深度であり、覆いの割合つきの組だけ5番目に履歴の覆いの割合が続く。変わるのは履歴の1番と履歴の覆いの割合の4番だけである。
//! 束縛の数が履歴の組の種類で変わるため、セットレイアウトを種類ごとに持つ。
//!
//! 履歴と履歴の覆いの割合だけを標本器つきで束縛するのは、写し戻した位置が画素の中心から外れるためである。残る3枚は自分の画素の
//! 位置をそのまま読み出すため、補間の丸めが入らない整数の位置の読み出しで足りる。

use ash::vk;

use super::images::履歴の枚数;
use super::履歴の組def::時間再構成の履歴の組Kind;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 束縛番号};

const 標本: vk::DescriptorType = vk::DescriptorType::SAMPLED_IMAGE;
const 標本器つき: vk::DescriptorType = vk::DescriptorType::COMBINED_IMAGE_SAMPLER;
const 画素段: vk::ShaderStageFlags = vk::ShaderStageFlags::FRAGMENT;

/// 色と奥行きだけの組の束縛の列。今のフレームの色・履歴の色と奥行き・動きベクトル・深度の順である。
pub(super) const 色と奥行きだけの束縛の宣言: 宣言した束縛List<4> = 宣言した束縛List::new([(束縛番号::new(0), 標本, 画素段), (束縛番号::new(1), 標本器つき, 画素段), (束縛番号::new(2), 標本, 画素段), (束縛番号::new(3), 標本, 画素段)]);

/// 覆いの割合つきの組の束縛の列。色と奥行きだけの組の4つに、履歴の覆いの割合が続く。
pub(super) const 覆いの割合つきの束縛の宣言: 宣言した束縛List<5> = 宣言した束縛List::new([
    (束縛番号::new(0), 標本, 画素段),
    (束縛番号::new(1), 標本器つき, 画素段),
    (束縛番号::new(2), 標本, 画素段),
    (束縛番号::new(3), 標本, 画素段),
    (束縛番号::new(4), 標本器つき, 画素段),
]);

/// 1つの宣言から作ったセットレイアウトと、そこから履歴の読み側ごとに割り当てたセット。
pub(super) struct 読む履歴ごとのセット<const 本数: usize> {
    レイアウト: 宣言から作ったセットレイアウト<本数>,
    pool: vk::DescriptorPool,
    セット一覧: [宣言から割り当てたセット<本数>; 履歴の枚数],
}

/// 履歴の組の種類ごとのセット。選択肢は、同じ視点の資源が持つ`時間再構成の履歴`の選択肢と同じ種類である。
pub(super) enum 時間再構成のディスクリプタ {
    色と奥行きだけ(読む履歴ごとのセット<4>),
    覆いの割合つき(読む履歴ごとのセット<5>),
}

impl 時間再構成のディスクリプタ {
    pub(super) fn try_new(device: &ash::Device, 履歴の組: 時間再構成の履歴の組Kind) -> Result<Self, レンダラーError> {
        match 履歴の組 {
            時間再構成の履歴の組Kind::色と奥行きだけ => 読む履歴ごとのセット::try_new(device, &色と奥行きだけの束縛の宣言).map(Self::色と奥行きだけ),
            時間再構成の履歴の組Kind::覆いの割合つき => 読む履歴ごとのセット::try_new(device, &覆いの割合つきの束縛の宣言).map(Self::覆いの割合つき),
        }
    }

    /// 履歴の`読み添字`の組を読むセット。
    pub(super) fn セットのハンドル(&self, 読み添字: usize) -> vk::DescriptorSet {
        match self {
            Self::色と奥行きだけ(セット) => セット.セット(読み添字).セットのハンドル(),
            Self::覆いの割合つき(セット) => セット.セット(読み添字).セットのハンドル(),
        }
    }

    pub(super) fn 破棄する(&self, device: &ash::Device) {
        match self {
            Self::色と奥行きだけ(セット) => セット.破棄する(device),
            Self::覆いの割合つき(セット) => セット.破棄する(device),
        }
    }
}

impl<const 本数: usize> 読む履歴ごとのセット<本数> {
    fn try_new(device: &ash::Device, 宣言: &宣言した束縛List<本数>) -> Result<Self, レンダラーError> {
        let レイアウト = 宣言.try_セットレイアウトを確保する(device)?;
        match try_プールを作ってセットを割り当てる(device, 宣言, &レイアウト) {
            Ok((pool, セット一覧)) => Ok(Self { レイアウト, pool, セット一覧 }),
            Err(エラー) => {
                レイアウト.破棄する(device);
                Err(エラー)
            }
        }
    }

    /// 履歴の`読み添字`の組を読むセット。
    pub(super) fn セット(&self, 読み添字: usize) -> &宣言から割り当てたセット<本数> {
        &self.セット一覧[読み添字]
    }

    fn 破棄する(&self, device: &ash::Device) {
        // 安全性: プールはSelfが唯一の所有者であり、その破棄がセットの解放を暗黙に行う。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
        self.レイアウト.破棄する(device);
    }
}

fn try_プールを作ってセットを割り当てる<const 本数: usize>(
    device: &ash::Device,
    宣言: &宣言した束縛List<本数>,
    レイアウト: &宣言から作ったセットレイアウト<本数>,
) -> Result<(vk::DescriptorPool, [宣言から割り当てたセット<本数>; 履歴の枚数]), レンダラーError> {
    let 枚数 = u32::try_from(履歴の枚数).unwrap_or_else(|_| panic!("履歴の枚数がu32に収まらない: {履歴の枚数}"));
    let 大きさ一覧 = 宣言.プールの内訳(枚数);
    let プール情報 = vk::DescriptorPoolCreateInfo::default().max_sets(枚数).pool_sizes(&大きさ一覧);
    // 安全性: deviceは生成済みで有効。
    let pool = unsafe { device.create_descriptor_pool(&プール情報, None)? };
    match レイアウト.try_プールからセットを割り当てる(device, pool, 履歴の枚数) {
        Ok(一覧) => match <[宣言から割り当てたセット<本数>; 履歴の枚数]>::try_from(一覧) {
            Ok(セット一覧) => Ok((pool, セット一覧)),
            Err(_) => panic!("割り当てたセットの件数が履歴の枚数と一致しない"),
        },
        Err(エラー) => {
            // 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
            unsafe { device.destroy_descriptor_pool(pool, None) };
            Err(エラー)
        }
    }
}
