//! @explain @contract @purpose @rejected パス別GPU計測の生成の局面。呼ばれるのはレンダラー生成時の1回だけであり、以降のフレームは参照と追加しかしない。
//!
//! 生成を分けるのは、タイムスタンプ非対応のデバイスで計測そのものを作らない判断がここにしか無いためである。
//! 非対応を無言の0ミリ秒で表すと、測れなかったことと0だったことが値から区別できなくなる。

use std::collections::HashMap;

use super::クエリプールdef;
use super::パス別GPU計測;
use super::フレームのgpu時間の記録def::フレームのGPU時間の記録;
use super::フレーム別の標本def::フレーム別の記録;
use super::合成区間の宣言def::合成区間の宣言;
use super::読み取り待ちのクエリ対応表def::読み取り待ちのクエリ対応表;
use crate::error::レンダラーError;

impl パス別GPU計測 {
    /// @explain @purpose `タイムスタンプ対応か`が`false`(timestamp_valid_bits == 0)の物理デバイスでは
    /// `None`を返す(判断30: 計測無効は型で表し、無言の0ミリ秒を返さない)。
    pub(crate) fn try_new(device: &ash::Device, タイムスタンプ対応か: bool, タイムスタンプ周期ns: f32, 合成区間一覧: Vec<合成区間の宣言>) -> Result<Option<Self>, レンダラーError> {
        if !タイムスタンプ対応か {
            return Ok(None);
        }
        let プール一覧 = クエリプールdef::try_進行中フレーム別のタイムスタンプクエリプールを生成する(device)?;
        Ok(Some(Self {
            プール一覧,
            タイムスタンプ周期ns,
            読み取り待ちの対応表: 読み取り待ちのクエリ対応表::empty(),
            合成区間一覧,
            パスごとの直近の標本map: HashMap::new(),
            フレーム別: フレーム別の記録::new(),
            フレームのgpu時間: フレームのGPU時間の記録::new(),
            上限超過で計測を省いたフレーム数: 0,
        }))
    }
}
