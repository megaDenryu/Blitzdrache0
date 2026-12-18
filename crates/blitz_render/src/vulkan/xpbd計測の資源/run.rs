//! @explain @purpose 計測の進行: 刻みごとに定数を書き、グラフを1回の送信で走らせ、完了を待ってタイムスタンプを読む。最後に読み戻しを1回送る。
//! 刻みごとに待つのは、提示も進行中フレームも無い検査の経路であり、刻みの合計を1フレームとして測るためである。

use super::readback::読み戻しの受け皿;
use super::timing::刻みごとのGPU計測;
use super::{XPBD計測の資源, params};
use crate::error::レンダラーError;
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::graph;
use crate::vulkan::headless::ウインドウなし実行GPU環境;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::vulkan::大気のベイク済み画像の資源::probe::検証観測;
use crate::xpbdソルバーの計測::{XPBDシェーダー, XPBD計測の条件, XPBD計測素材};
use crate::パス時間の分布::{パス時間の分布, フレーム別の標本};

/// @explain @contract 走らせて読み戻した中身。検証層の観測は呼び出し元が環境の破棄の後に採る。
pub(crate) struct 読み戻しの中身 {
    pub(crate) 位置: Vec<[f32; 4]>,
    pub(crate) ラグランジュ乗数: Vec<f32>,
    pub(crate) 刻み別のgpu時間: Vec<フレーム別の標本>,
    pub(crate) gpu時間の分布一覧: Vec<(&'static str, パス時間の分布)>,
    pub(crate) バッファの合計バイト数: u64,
    pub(crate) 刻みごとの計算の発行数: u32,
}

impl XPBD計測の資源 {
    pub(super) fn try_走らせる(&self, 環境: &ウインドウなし実行GPU環境, 条件: &XPBD計測の条件, 受け皿: &読み戻しの受け皿) -> Result<読み戻しの中身, レンダラーError> {
        let mut 計測 = 刻みごとのGPU計測::try_new(環境, 条件.方式)?;
        let 結果 = self.try_計測しながら走らせる(環境, 条件, 受け皿, &mut 計測);
        計測.破棄する(環境.device());
        結果
    }

    fn try_計測しながら走らせる(
        &self, 環境: &ウインドウなし実行GPU環境, 条件: &XPBD計測の条件, 受け皿: &読み戻しの受け皿, 計測: &mut 刻みごとのGPU計測
    ) -> Result<読み戻しの中身, レンダラーError> {
        let device = 環境.device();
        let mut 刻みごとの計算の発行数 = 0;
        for 刻み in &条件.刻みの定数一覧 {
            self.バッファ.try_定数を書き込む(device, &環境.as送信の完了を待ち終えた環境(), &params::toバイト列(self.点の数, self.拘束の数, 刻み))?;
            let 一時 = 環境.try_gpu命令を積み始める()?;
            let パスのクエリ = 計測.積み始める(一時.積み先());
            let mut グラフ = graph::グラフ::new();
            let ハンドル = self.登録する(&mut グラフ);
            刻みごとの計算の発行数 = self.固定刻み1本ぶんの工程を積む(&mut グラフ, &ハンドル, 条件.反復回数);
            let マッピング = graph::グラフ実行器::new(一時.積み先(), パスのクエリ.as_ref()).グラフを積む(グラフ);
            一時.try_送信して完了を待つ()?;
            計測.刻みを読み取る(device, マッピング);
        }
        let 一時 = 環境.try_gpu命令を積み始める()?;
        let mut グラフ = graph::グラフ::new();
        let ハンドル = self.登録する(&mut グラフ);
        受け皿.コピーを積む(&mut グラフ, ハンドル.点, ハンドル.ラグランジュ乗数);
        graph::グラフ実行器::new(一時.積み先(), None).グラフを積む(グラフ);
        一時.try_送信して完了を待つ()?;
        let (位置, ラグランジュ乗数) = 受け皿.try_読む(device)?;
        Ok(読み戻しの中身 {
            位置,
            ラグランジュ乗数,
            刻み別のgpu時間: 計測.刻み別の標本一覧(),
            gpu時間の分布一覧: 計測.分布一覧(),
            バッファの合計バイト数: self.バッファ.方式が使うバイト数(条件.方式),
            刻みごとの計算の発行数,
        })
    }
}

/// @explain ウインドウもスワップチェーンも作らずにGPUを初期化し、方式の工程を刻み数ぶん走らせて位置と乗数とGPU時間を読み戻す。
pub(crate) fn try_走らせて読み戻す(素材: &XPBD計測素材, 条件: &XPBD計測の条件, シェーダー: &XPBDシェーダー) -> Result<(読み戻しの中身, 検証観測), レンダラーError> {
    let 環境 = ウインドウなし実行GPU環境::try_new()?;
    let 結果 = try_環境で走らせる(&環境, 素材, 条件, シェーダー);
    let 観測 = 検証観測::環境を破棄して観測する(&環境);
    Ok((結果?, 観測))
}

fn try_環境で走らせる(環境: &ウインドウなし実行GPU環境, 素材: &XPBD計測素材, 条件: &XPBD計測の条件, シェーダー: &XPBDシェーダー) -> Result<読み戻しの中身, レンダラーError> {
    let device = 環境.device();
    let 確保係 = 環境.資源の確保係を貸す();
    let 転送環境 = 環境.try_転送実行環境を生成する()?;
    let 結果 = XPBD計測の資源::try_new(ステージング経由の転送係::new(&確保係, &転送環境), 素材, 条件, シェーダー).and_then(|資源| {
        let 結果 = 資源.try_読み戻しの受け皿を確保する(&確保係).and_then(|受け皿| {
            let 結果 = 資源.try_走らせる(環境, 条件, &受け皿);
            受け皿.破棄する(device);
            結果
        });
        資源.破棄する(device);
        結果
    });
    転送環境.破棄する();
    結果
}
