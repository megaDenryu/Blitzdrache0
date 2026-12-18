//! @explain @purpose 検収が与えた合成入力4枚を保持し、毎フレームそれを時間再構成のパスが読む画像へ書き戻す資源。担当するのは、4枚をホスト可視バッファへ写して持ち続けることと、そのバッファから画像への転送をパス1本として差し出すことである。
//!
//! バッファを持ち続けるのは、シーン描画が毎フレーム今のフレームの色と動きベクトルを上書きし、時間再構成のパスが毎フレーム履歴の書き込み側を上書きするためである。1度だけ書き込む形にすると、次のフレームには本番の描画結果へ戻る。この資源が在るのは検収の実行だけである。本番の起動では`None`を持ち、パスも1本積まれない。

#[path = "injection/buffers.rs"]
mod buffers;
#[path = "injection/pass.rs"]
mod pass;
#[path = "injection/バイト列のレイアウト.rs"]
mod バイト列のレイアウト;

use ash::vk;

pub(crate) use pass::{合成入力の書き戻し先, 合成入力の注入入力};

use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use buffers::{to配列, 注入のバッファ一覧を片付ける};
use バイト列のレイアウト::{半精度のバイト列へ写す, 単精度のバイト列へ写す};

use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::時間再構成::時間再構成の合成入力;

impl super::時間再構成の資源 {
    /// @explain @contract 検収が焼いた合成入力を持たせる。既に持たせてあれば入れ替える。前提: 呼び出し元はGPUの全作業完了を待ってから呼ぶ(旧いバッファをその場で破棄するため)。
    pub(crate) fn try_set合成入力(&mut self, 確保係: &GPU資源の確保係<'_>, 入力: &時間再構成の合成入力) -> Result<(), レンダラーError> {
        let device = 確保係.論理デバイス();
        let 新しい注入 = 合成入力の注入::try_new(確保係, 入力)?;
        if let Some(旧い) = self.合成入力の注入.replace(新しい注入) {
            旧い.破棄する(device);
        }
        Ok(())
    }

    /// @explain そのフレームの転送パスへ渡す入力。持たせていなければ`None`であり、パスを1本も積まない。
    pub(crate) fn 合成入力の注入入力(&self) -> Option<合成入力の注入入力> {
        self.合成入力の注入.as_ref().map(合成入力の注入::to描画入力)
    }
}

pub(crate) struct 合成入力の注入 {
    バッファ一覧: [専用メモリ付きバッファ; 4],
    寸法: vk::Extent2D,
}

impl 合成入力の注入 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, 入力: &時間再構成の合成入力) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let バイト列一覧 = [
            半精度のバイト列へ写す(入力.今のフレームの色()),
            半精度のバイト列へ写す(入力.履歴()),
            半精度のバイト列へ写す(入力.動きベクトル()),
            単精度のバイト列へ写す(入力.深度()),
        ];
        let mut 確保済み = Vec::with_capacity(バイト列一覧.len());
        for バイト列 in &バイト列一覧 {
            let 結果 = 確保係.try_ホスト可視バッファを確保して書き込む(バイト列, vk::BufferUsageFlags::TRANSFER_SRC);
            match 結果 {
                Ok(組) => 確保済み.push(組),
                Err(エラー) => {
                    注入のバッファ一覧を片付ける(device, &確保済み);
                    return Err(エラー);
                }
            }
        }
        Ok(Self {
            バッファ一覧: to配列(確保済み),
            寸法: vk::Extent2D {
                width: 入力.寸法().幅(),
                height: 入力.寸法().高さ(),
            },
        })
    }

    pub(crate) fn to描画入力(&self) -> 合成入力の注入入力 {
        合成入力の注入入力 {
            今のフレームの色: self.バッファ一覧[0].バッファのハンドル(),
            履歴: self.バッファ一覧[1].バッファのハンドル(),
            動きベクトル: self.バッファ一覧[2].バッファのハンドル(),
            深度: self.バッファ一覧[3].バッファのハンドル(),
            寸法: self.寸法,
        }
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        注入のバッファ一覧を片付ける(device, &self.バッファ一覧);
    }
}
