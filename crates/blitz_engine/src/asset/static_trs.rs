//! 静的TRS: glTFノードのバインド時ローカル姿勢(アニメーション適用前の値)。

use super::静的TRSの生成errordef::静的TRSの生成Error;

/// 平行移動・回転(クォータニオンxyzw)・スケールの組。
///
/// アニメーションチャンネルが無い成分の既定値として使う(判断49: glTF仕様では
/// チャンネルが無いプロパティはこのバインド時静的値を使う。恒等ではない)。
/// 構築後は値が変わらない。全成分は有限である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 静的TRS {
    平行移動: [f32; 3],
    回転: [f32; 4],
    スケール: [f32; 3],
}

impl Default for 静的TRS {
    /// 移動なし・回転なし・等倍の姿勢。
    fn default() -> Self {
        Self { 平行移動: [0.0; 3], 回転: [0.0, 0.0, 0.0, 1.0], スケール: [1.0; 3] }
    }
}

impl 静的TRS {
    /// 平行移動だけを替えた姿勢を作る。非有限の成分があれば拒む。
    pub fn try_with平行移動(&self, 平行移動: [f32; 3]) -> Result<Self, 静的TRSの生成Error> {
        if !平行移動.iter().all(|成分| 成分.is_finite()) {
            return Err(静的TRSの生成Error::平行移動が非有限);
        }
        Ok(Self { 平行移動, ..*self })
    }

    /// 回転だけを替えた姿勢を作る。非有限の成分があれば拒む。
    pub fn try_with回転(&self, 回転: [f32; 4]) -> Result<Self, 静的TRSの生成Error> {
        if !回転.iter().all(|成分| 成分.is_finite()) {
            return Err(静的TRSの生成Error::回転が非有限);
        }
        Ok(Self { 回転, ..*self })
    }

    /// スケールだけを替えた姿勢を作る。非有限の成分があれば拒む。
    pub fn try_withスケール(&self, スケール: [f32; 3]) -> Result<Self, 静的TRSの生成Error> {
        if !スケール.iter().all(|成分| 成分.is_finite()) {
            return Err(静的TRSの生成Error::スケールが非有限);
        }
        Ok(Self { スケール, ..*self })
    }

    pub fn 平行移動(&self) -> [f32; 3] {
        self.平行移動
    }

    pub fn 回転(&self) -> [f32; 4] {
        self.回転
    }

    pub fn スケール(&self) -> [f32; 3] {
        self.スケール
    }
}
