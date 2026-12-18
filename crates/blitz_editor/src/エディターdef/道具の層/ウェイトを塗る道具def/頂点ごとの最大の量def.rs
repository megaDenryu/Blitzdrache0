//! @explain @purpose @external @see 頂点ごとの最大の量: ストロークのあいだに、ブラシが各頂点へ届いた量のうち最大のもの。
//! カーソルが動くたびに、当たった点から各頂点までの距離で、ブラシの設定が決める減衰の割合とブラシの強さの積を求め、頂点ごとの最大を覚える。同じ所に止めても量は増えず、フレームの速さで結果が変わらない(Blender の Accumulate を切ったときと同じ)。
//! 参照: `_doc/設計/モデル編集の道具の骨格とスキンウェイト/任務2bの設計.md` の決め4。

use std::collections::HashMap;

use blitz_design::MEntity;
use blitz_editor_view::ブラシの設定;
use blitz_math::try_to単精度の無次元量;
use blitz_model_editing_core::{スキンの重み, 位相つきのメッシュ, 頂点ごとの塗る量, 頂点ごとの塗る量の生成Error, 頂点の識別子};
use blitz_model_editing_view::{ブラシの当たり, 影響半径の中の頂点};

use super::頂点ごとの最大の量の世代番号def::頂点ごとの最大の量の世代番号;

/// @explain @purpose 頂点ごとの最大の量とは、ストロークのあいだにブラシが届いた頂点の識別子ごとの、塗る量(スキンの重み)の最大と、量が替わった回数に当たる世代の組のことである。量が替わるたびに書き換えるため、設計解釈マーカーを付けない。
#[derive(Default)]
pub(super) struct 頂点ごとの最大の量 {
    量: HashMap<頂点の識別子, スキンの重み>,
    世代: 頂点ごとの最大の量の世代番号,
}

impl 頂点ごとの最大の量 {
    /// @explain 量が替わった回数に当たる世代。仮の形を作り直すかを、前に作った世代と比べて決めるために読む。
    pub(super) fn 世代(&self) -> 頂点ごとの最大の量の世代番号 {
        self.世代
    }

    /// @explain 当たりの影響半径の中の頂点ごとに、ブラシの設定が決める量を求め、前の量より大きい頂点の量を置き換える。1つでも量が替わったなら世代を進めて真を返す。
    pub(super) fn 当たりの量を足す(&mut self, 当たり: &ブラシの当たり, ブラシ: &ブラシの設定) -> bool {
        let 変わった = 当たり
            .影響半径の中の頂点list()
            .iter()
            .filter_map(|頂点| Some((頂点.識別子(), calc量(頂点, ブラシ)?)))
            .fold(false, |変わったか, (識別子, 量)| self.大きければ置き換える(識別子, 量) || 変わったか);
        if 変わった {
            self.世代 = self.世代.次();
        }
        変わった
    }

    /// @explain 届いた量を、スキンの層の結果のメッシュの頂点の順に、頂点ごとの塗る量にする。メッシュに無い頂点(スキンの層より上の層だけにある頂点)は落とす。1つも残らなければ無い。
    pub(super) fn try_to塗る量(&self, メッシュ: &位相つきのメッシュ) -> Result<Option<頂点ごとの塗る量>, 頂点ごとの塗る量の生成Error> {
        let 組list: Vec<_> = メッシュ.頂点list().iter().filter_map(|頂点| Some((頂点.識別子().clone(), *self.量.get(頂点.識別子())?))).collect();
        if 組list.is_empty() {
            return Ok(None);
        }
        頂点ごとの塗る量::try_from組list(組list).map(Some)
    }

    // @explain 頂点の量が前より大きいとき(前が無いときを含む)だけ置き換え、置き換えたなら真を返す。
    fn 大きければ置き換える(&mut self, 識別子: &頂点の識別子, 量: スキンの重み) -> bool {
        match self.量.get_mut(識別子) {
            Some(前) if *前 >= 量 => false,
            Some(前) => {
                *前 = 量;
                true
            }
            None => {
                self.量.insert(識別子.clone(), 量);
                true
            }
        }
    }
}

// @explain 頂点の量。当たった点からの距離の減衰の割合に、ブラシの強さを掛けた値である。半径の外の頂点は無い。
fn calc量(頂点: &影響半径の中の頂点, ブラシ: &ブラシの設定) -> Option<スキンの重み> {
    let 割合 = ブラシ.calc減衰の割合(頂点.当たった点からの距離())?.値() * f64::from(ブラシ.強さ().割合());
    スキンの重み::try_from実数(try_to単精度の無次元量(割合).ok()?).ok()
}
