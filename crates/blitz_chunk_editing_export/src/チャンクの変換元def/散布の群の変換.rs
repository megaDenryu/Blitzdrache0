//! @explain @coupled @purpose @rejected 散布の群の変換。受け取るのは変換元、返すのはチャンクのJSONへ書く散布の群のListである。
//!
//! 個体の位置は、ネイティブの編集のモデルが散布の設定と道路と建物の除外から計算する位置をそのまま使う。
//! ネイティブのモデルは個体の識別子を持たないため、チャンクの座標と個体の位置から作る。並び順の番号から作ると、建物や道路で除外される個体が変わったときに残った個体の番号がずれ、識別子から決まる木の向きと大きさが変わるためである。位置が同じ個体は同じ識別子、違う個体は違う識別子になる。

use std::collections::HashSet;

use blitz_asset_compiler::{
    エディターチャンク::{書き出す散布の個体, 書き出す散布の群},
    植生定義ID,
};
use blitz_chunk_editing_core::{チャンクの北西の角から測った水平の位置, 散布の個体List};

use super::チャンクの変換元;
use crate::チャンクの変換Error;
use crate::実行時のチャンク内座標def::実行時のチャンク内座標;

/// @external @contract コンパイラの植生定義の正本が持つ針葉樹の識別子。ネイティブの編集は散布の種類を選べず、針葉樹1種に固定である。
const 針葉樹の植生定義の識別子: &str = "conifer";

impl チャンクの変換元<'_> {
    /// @explain @contract チャンクの散布の個体を、針葉樹の1つの群にする。個体が1つも無いチャンクは群を作らない。
    pub(crate) fn try_to散布の群list(&self) -> Result<Vec<書き出す散布の群>, チャンクの変換Error> {
        let 位置の一覧 = 散布の個体List::try_from範囲のチャンク(self.ファイル, &self.範囲).map_err(チャンクの変換Error::散布の個体の位置を計算できない)?;
        if 位置の一覧.個体の数() == 0 {
            return Ok(Vec::new());
        }
        let mut 識別子set = HashSet::new();
        let mut 個体list = Vec::new();
        for 位置 in 位置の一覧.位置list() {
            let (識別子, 個体) = self.try_to識別子と散布の個体(*位置)?;
            if !識別子set.insert(識別子.clone()) {
                return Err(チャンクの変換Error::散布の個体の識別子が重なった { 識別子 });
            }
            個体list.push(個体);
        }
        let 植生の定義 = 植生定義ID::try_new(針葉樹の植生定義の識別子).map_err(チャンクの変換Error::植生定義IDを作れない)?;
        Ok(vec![書き出す散布の群::from植生の定義と個体list(植生の定義, 個体list)])
    }

    /// @explain @contract @purpose 識別子は、単精度へ狭めた東と南の長さのビット列から作る。負のゼロは正のゼロへそろえ、同じ位置が違う識別子にならないようにする。
    fn try_to識別子と散布の個体(&self, 位置: チャンクの北西の角から測った水平の位置) -> Result<(String, 書き出す散布の個体), チャンクの変換Error> {
        let 座標 = 実行時のチャンク内座標::try_from北西の角から測った位置(位置)?;
        let チャンク = self.範囲.チャンク座標();
        let (東, 南) = (座標.東へ測った長さ(), 座標.南へ測った長さ());
        let 識別子 = format!("散布-x{}z{}-e{:08x}s{:08x}", チャンク.東西の番号(), チャンク.南北の番号(), (東.値() + 0.0).to_bits(), (南.値() + 0.0).to_bits());
        Ok((識別子.clone(), 書き出す散布の個体::from配置識別子と東へ測った長さと南へ測った長さ(識別子, 東, 南)))
    }
}
