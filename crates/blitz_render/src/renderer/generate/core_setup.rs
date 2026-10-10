//! GPU環境の生成と、その環境を材料にする最初の資源(提示・実表示計測)の取得を1つの束にまとめる工程。
//! `generate_resources`より前の依存段であり、後続段が要る材料をこの束が全部そろえる。

use crate::error::レンダラーError;
use crate::extent::ウィンドウ寸法;
use crate::present_display::実表示計測要求;
use crate::renderer::presentation::提示;
use crate::renderer::ウィンドウのハンドルの元;
use crate::validation_counter::検証カウンタ;
use crate::vulkan;
use crate::vulkan::gpu_environment::GPU環境;
use crate::提示の方式の定義::提示の方式;
use std::sync::Arc;

pub(super) struct コア資源 {
    pub(super) 環境: GPU環境,
    pub(super) 提示: 提示,
    pub(super) 検証カウンタ: 検証カウンタ,
    pub(super) タイムスタンプ対応か: bool,                     // 選定したキューファミリのtimestamp_valid_bits > 0 か(判断30)。
    pub(super) タイムスタンプ周期ns: f32,                      // `vk::PhysicalDeviceLimits::timestamp_period`(1tickあたりのns)。
    pub(super) 実表示計測: vulkan::present_timing::実表示計測, // 実表示時刻計測の使用可否。非対応環境でも生成は成立し、記録開始時に非対応を返す。
}

/// 提示の生成が失敗したときは、GPU環境を破棄してから値を捨てる。提示の生成は失敗するとき自分の作りかけを破棄するため、このとき論理デバイスから作った資源は残っていない。
pub(super) fn try_コア資源を組み立てる(
    ハンドルの元: Arc<dyn ウィンドウのハンドルの元>, 寸法: ウィンドウ寸法, 実表示計測要求: 実表示計測要求, 提示の方式: 提示の方式
) -> Result<コア資源, レンダラーError> {
    let 検証カウンタ = 検証カウンタ::new();
    let 環境 = GPU環境::try_new(ハンドルの元, &検証カウンタ, 実表示計測要求)?;
    let 実表示計測 = 環境.to実表示計測();
    let 提示 = match 提示::try_new(&環境, 寸法, 提示の方式) {
        Ok(値) => 値,
        Err(誤り) => {
            環境.破棄する();
            return Err(誤り);
        }
    };
    let (タイムスタンプ対応か, タイムスタンプ周期ns) = 環境.物理デバイス問い合わせ().タイムスタンプ計測条件を調べる(環境.キューファミリ添字());

    Ok(コア資源 {
        環境,
        提示,
        検証カウンタ,
        タイムスタンプ対応か,
        タイムスタンプ周期ns,
        実表示計測,
    })
}

impl コア資源 {
    /// 後に続く資源の生成が途中で失敗したときに呼ぶ。作りかけの資源は片付ける手段が無いため論理デバイスごと残し、GPUの完了を待ってから、提示とウィンドウに結び付く描画面を破棄する。ハンドルの元はこの値が捨てられるときに手放される。
    pub(super) fn 後続の生成の失敗の後に描画面を破棄する(self) {
        // 破棄の経路には失敗の伝播先が無いため、待機の失敗は捨てる(レンダラーの破棄と同じ扱い)。
        let _ = self.環境.try_gpuの全作業完了を待つ();
        self.提示.破棄する(&self.環境);
        self.環境.論理デバイスの資源を残して描画面だけを破棄する();
    }
}
