//! @explain @contract @rejected @see cpal の出口: cpal で既定の出力機器を既定の設定で開き、声を受け取る側を出力コールバックで駆動する処理。cpal を使うのはこのモジュールだけである(判断2)。
//! 受け取るのは受け渡し所と、起動結果を主スレッドへ返す送信側と、終了通知を待つ受信側である。音の出口のスレッドの中で呼ばれ、終了通知を受けるまでストリームを持ち続ける。
//! 出口の標本の形式は、cpal が既定として返しうる整数と浮動小数の全部を、cpal の標本の変換で扱う。機器が途中で外れたときの開き直しは作らない(節14 の 5-6)。

use std::num::NonZeroU16;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, SyncSender};

use blitz_audio::{標本化周波数, 音の出口の形};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};

use super::声の受け渡し所def::声の受け渡し所;
use super::声を受け取る側def::声を受け取る側;
use crate::音の出口を開けないError;

/// @explain 既定の出力機器を開いて鳴らし始め、起動結果を知らせ、終了通知を受けるまでストリームを持つ。
pub(super) fn 開いて終わりまで鳴らす(受け渡し所: Arc<声の受け渡し所>, 起動結果の送信側: SyncSender<Result<(), 音の出口を開けないError>>, 終了通知の受信側: Receiver<()>) {
    match try_開く(受け渡し所) {
        Ok(ストリーム) => {
            if 起動結果の送信側.send(Ok(())).is_ok() {
                let _ = 終了通知の受信側.recv();
            }
            drop(ストリーム);
        }
        Err(エラー) => {
            let _ = 起動結果の送信側.send(Err(エラー));
        }
    }
}

fn try_開く(受け渡し所: Arc<声の受け渡し所>) -> Result<cpal::Stream, 音の出口を開けないError> {
    let 機器 = cpal::default_host().default_output_device().ok_or(音の出口を開けないError::出力機器が無い)?;
    let 既定の設定 = 機器.default_output_config().map_err(|エラー| 開けない理由("既定の設定を読めない", &エラー))?;
    let 標本化周波数 = 標本化周波数::try_new(既定の設定.sample_rate()).map_err(|エラー| 開けない理由("既定の標本化周波数を扱えない", &エラー))?;
    let チャンネルの数 = NonZeroU16::new(既定の設定.channels()).ok_or(音の出口を開けないError::機器を開けない {
        理由: "既定のチャンネルの数が0である".to_owned(),
    })?;
    let 受け取る側 = 声を受け取る側::new(受け渡し所, 音の出口の形::new(標本化周波数, チャンネルの数));
    let ストリーム設定 = 既定の設定.config();
    let ストリーム = match 既定の設定.sample_format() {
        SampleFormat::I8 => try_ストリームを作る::<i8>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::I16 => try_ストリームを作る::<i16>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::I24 => try_ストリームを作る::<cpal::I24>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::I32 => try_ストリームを作る::<i32>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::I64 => try_ストリームを作る::<i64>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::U8 => try_ストリームを作る::<u8>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::U16 => try_ストリームを作る::<u16>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::U24 => try_ストリームを作る::<cpal::U24>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::U32 => try_ストリームを作る::<u32>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::U64 => try_ストリームを作る::<u64>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::F32 => try_ストリームを作る::<f32>(&機器, ストリーム設定, 受け取る側),
        SampleFormat::F64 => try_ストリームを作る::<f64>(&機器, ストリーム設定, 受け取る側),
        扱えない形式 => {
            return Err(音の出口を開けないError::機器を開けない {
                理由: format!("既定の標本の形式 {扱えない形式:?} を扱えない"),
            });
        }
    }?;
    ストリーム.play().map_err(|エラー| 開けない理由("再生を始められない", &エラー))?;
    Ok(ストリーム)
}

// @contract @explain @see 出力コールバックは、受け取る側へ処理を委譲するだけにする。音を出すスレッドで待たず・確保せず・解放しない守り方は、受け取る側の書き込むメソッドの注釈にある。
// ストリームのエラーコールバックは何もしない。最小の通しでは、出口が止まったら、声は黙って鳴らない(判断7)。
fn try_ストリームを作る<T>(機器: &cpal::Device, 設定: cpal::StreamConfig, mut 受け取る側: 声を受け取る側) -> Result<cpal::Stream, 音の出口を開けないError>
where
    T: SizedSample + FromSample<f64> + 'static,
{
    機器
        .build_output_stream::<T, _, _>(
            設定,
            move |出口の標本列: &mut [T], _: &cpal::OutputCallbackInfo| 受け取る側.出口の標本列へ書き込む(出口の標本列, <T as Sample>::from_sample::<f64>),
            |_: cpal::Error| {},
            None,
        )
        .map_err(|エラー| 開けない理由("ストリームを作れない", &エラー))
}

fn 開けない理由(何をしていて: &str, エラー: &dyn std::fmt::Display) -> 音の出口を開けないError {
    音の出口を開けないError::機器を開けない {
        理由: format!("{何をしていて}: {エラー}")
    }
}
