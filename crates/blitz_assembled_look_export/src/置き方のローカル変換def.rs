//! @explain @contract 置き方のローカル変換: 組んだ建物が部品を置いた位置・回転・倍率を、プレハブのインスタンスのローカル変換にする。
//! ゲームの展開が出した配置の値を、そのまま使う。値を丸めたり、軸を入れ替えたりしない。

use blitz_asset_compiler::組んだ建物の置き方;
use blitz_math::{クォータニオン, ローカル, 位置, 軸ごとの倍率};
use blitz_prefab_editing_core::ローカル変換;

use crate::見た目のプレハブの書き出しError;

/// @explain 置き方のローカル変換とは、組んだ建物が部品を1件置いた置き方を、建物の根から見た、部品のインスタンスのローカル変換として読む操作のことである。
pub(crate) struct 置き方のローカル変換<'置き方> {
    置き方: &'置き方 組んだ建物の置き方,
}

impl<'置き方> 置き方のローカル変換<'置き方> {
    pub(crate) fn from置き方(置き方: &'置き方 組んだ建物の置き方) -> Self {
        Self { 置き方 }
    }

    /// @explain @contract ローカル変換にする。値が有限でないか、回転の長さがほぼ0なら、断る。
    pub(crate) fn try_toローカル変換(&self) -> Result<ローカル変換, 見た目のプレハブの書き出しError> {
        let 配置 = self.置き方.配置();
        let 作れない = |理由: String| 見た目のプレハブの書き出しError::ローカル変換を作れない {
            名前: self.置き方.部品().文字列().to_owned(),
            理由,
        };
        let 平行移動 = 位置::<ローカル>::try_from_xyz配列(配置.平行移動()).map_err(|理由| 作れない(理由.to_string()))?;
        let 回転 = クォータニオン::<ローカル, ローカル>::try_from_xyzw配列(配置.回転()).map_err(|理由| 作れない(理由.to_string()))?;
        let 大きさ = 軸ごとの倍率::try_from_xyz配列(配置.スケール()).map_err(|理由| 作れない(理由.to_string()))?;
        ローカル変換::try_from位置と回転と大きさ(平行移動, 回転, 大きさ).map_err(|理由| 作れない(理由.to_string()))
    }
}
