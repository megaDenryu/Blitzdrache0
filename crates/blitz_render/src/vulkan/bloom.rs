//! @explain @purpose 光のにじみピラミッドの視点ごとのディスクリプタ群(判断41)。
//! パイプライン3本(前処理・縮小・拡大)は全視点で共有するため、レンダラーが`光のにじみのパイプラインdef`の型で持ち、ここは持たない。
//! サンプラーとレイアウトはウインドウ寸法に依存せず永続し、ディスクリプタ(プールとセット)は段数が解像度依存のためピラミッドの作り直しと連動して作り直す。
//! `セット群`はその作り直しのたびに丸ごと入れ替わるため、作り直しの途中で失敗したときに破棄済みのプールが残らないよう、
//! 有無を`Option`で表して破棄済みの状態を`None`で持つ。
//! 寸法に依らない部分の生成手順は`create`、ディスクリプタは`descriptor`、ビュー束縛は`rebind`、共有のパイプラインは`光のにじみのパイプラインdef`にある。

#[path = "bloom/create.rs"]
mod create;
#[path = "bloom/descriptor.rs"]
mod descriptor;
#[path = "bloom/rebind.rs"]
mod rebind;
#[path = "bloom/光のにじみのパイプラインdef.rs"]
mod 光のにじみのパイプラインdef;

pub(crate) use 光のにじみのパイプラインdef::光のにじみのパイプライン;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::宣言から作ったセットレイアウト;
use crate::vulkan::光のにじみピラミッド::光のにじみピラミッド;

pub(crate) struct 光のにじみの資源 {
    サンプラー: vk::Sampler,
    単一読みレイアウト: 宣言から作ったセットレイアウト<1>,
    二読みレイアウト: 宣言から作ったセットレイアウト<2>,
    セット群: Option<descriptor::光のにじみセット群>, // ピラミッドを作り直すたびに丸ごと入れ替える
}

impl 光のにじみの資源 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, hdrビュー: vk::ImageView, ピラミッド: &光のにじみピラミッド) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let mut 資源 = Self::try_サンプラーとレイアウトから作る(確保係)?;
        if let Err(エラー) = 資源.try_ディスクリプタを作り直す(device, hdrビュー, ピラミッド) {
            資源.破棄する(device);
            return Err(エラー);
        }
        Ok(資源)
    }

    /// @explain @contract ピラミッドを作り直した後(生成直後・リサイズ後)に呼び、プールとセットを段数に合わせて
    /// 作り直してビューを束縛する。
    /// 前提: 呼び出し時点でGPUがこれらのディスクリプタセットを使用していないこと(device_wait_idle後)。
    pub(crate) fn try_ディスクリプタを作り直す(&mut self, device: &ash::Device, hdrビュー: vk::ImageView, ピラミッド: &光のにじみピラミッド) -> Result<(), レンダラーError> {
        // @contract 注意: 旧いセット群を先に外してから破棄する。以降の生成が失敗して抜けたとき、破棄済みのプールが残っていると`破棄する`が二重破棄する。
        if let Some(旧い) = self.セット群.take() {
            旧い.破棄する(device);
        }
        self.セット群 = Some(descriptor::光のにじみセット群::try_from段数(device, &self.単一読みレイアウト, &self.二読みレイアウト, ピラミッド.縮小一覧.len())?);
        self.ビューをディスクリプタへ結ぶ(device, hdrビュー, ピラミッド);
        Ok(())
    }

    /// @explain @contract フレームの命令を積む工程とビューの束縛へ渡す境界。
    /// 前提: 生成の直後にセット群が入っており、`None`は呼び出し規律の破れである。
    pub(crate) fn 確保済みのセット群(&self) -> &descriptor::光のにじみセット群 {
        self.セット群.as_ref().unwrap_or_else(|| panic!("光のにじみのセット群が未確保のまま参照された"))
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: 各ハンドルはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        if let Some(セット群) = &self.セット群 {
            セット群.破棄する(device);
        }
        // @safety 安全性: samplerはSelfが唯一の所有者である。
        unsafe { device.destroy_sampler(self.サンプラー, None) };
        self.二読みレイアウト.破棄する(device);
        self.単一読みレイアウト.破棄する(device);
    }
}
