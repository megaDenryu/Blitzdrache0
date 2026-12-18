//! @explain @purpose 光のにじみ用ディスクリプタ: 単一読み(binding0のみ)と二読み(binding0+1)の2つの束縛の宣言と、
//! その宣言から作る2つのレイアウトである。段数に応じたプールとセット群の割り当ては`allocate`にある。
//! 分けるのは、レイアウトがウインドウ寸法に依存せず1度だけ作られるのに対し、セット群がピラミッドの作り直しごとに
//! 取り直されるためであり、呼ばれる時点と回数が違う。

#[path = "descriptor/allocate.rs"]
mod allocate;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 束縛番号};

const 標本器つき: vk::DescriptorType = vk::DescriptorType::COMBINED_IMAGE_SAMPLER;
const 画素段: vk::ShaderStageFlags = vk::ShaderStageFlags::FRAGMENT;

/// @explain 読み元1枚のセットの宣言。前処理と縮小が使う。
pub(super) const 単一読みの宣言: 宣言した束縛List<1> = 宣言した束縛List::new([(束縛番号::new(0), 標本器つき, 画素段)]);

/// @explain 読み元2枚のセットの宣言。拡大が1段小さい結果と同じ段の縮小結果を混ぜるために使う。
pub(super) const 二読みの宣言: 宣言した束縛List<2> = 宣言した束縛List::new([(束縛番号::new(0), 標本器つき, 画素段), (束縛番号::new(1), 標本器つき, 画素段)]);

pub(crate) struct 光のにじみセット群 {
    プール: vk::DescriptorPool,
    pub(super) 前処理セット: 宣言から割り当てたセット<1>,
    pub(super) 縮小セット一覧: Vec<宣言から割り当てたセット<1>>,
    pub(super) 拡大セット一覧: Vec<宣言から割り当てたセット<2>>,
}

impl 光のにじみセット群 {
    pub(super) fn 束ねる(
        プール: vk::DescriptorPool, 前処理セット: 宣言から割り当てたセット<1>, 縮小セット一覧: Vec<宣言から割り当てたセット<1>>, 拡大セット一覧: Vec<宣言から割り当てたセット<2>>
    ) -> Self {
        Self {
            プール,
            前処理セット,
            縮小セット一覧,
            拡大セット一覧,
        }
    }

    /// @explain フレームの命令を積む工程が束縛するセットのハンドル。前処理・縮小の列・拡大の列の順で返る。
    pub(crate) fn 束縛するセットのハンドル(&self) -> (vk::DescriptorSet, Vec<vk::DescriptorSet>, Vec<vk::DescriptorSet>) {
        (
            self.前処理セット.セットのハンドル(),
            self.縮小セット一覧.iter().map(宣言から割り当てたセット::セットのハンドル).collect(),
            self.拡大セット一覧.iter().map(宣言から割り当てたセット::セットのハンドル).collect(),
        )
    }

    /// @contract @external 前提: 呼び出し元はGPU側の使用完了を保証する。プールの破棄がセットの解放を暗黙に行う。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: プールはSelfが唯一の所有者である。
        unsafe { device.destroy_descriptor_pool(self.プール, None) };
    }
}

/// @explain 単一読み(前処理・縮小用)と二読み(拡大用)のレイアウトを作る。失敗時は前者を片付ける。
pub(super) fn try_レイアウト2種を作る(device: &ash::Device) -> Result<(宣言から作ったセットレイアウト<1>, 宣言から作ったセットレイアウト<2>), レンダラーError> {
    let 単一読み = 単一読みの宣言.try_セットレイアウトを確保する(device)?;
    match 二読みの宣言.try_セットレイアウトを確保する(device) {
        Ok(二読み) => Ok((単一読み, 二読み)),
        Err(エラー) => {
            単一読み.破棄する(device);
            Err(エラー)
        }
    }
}
