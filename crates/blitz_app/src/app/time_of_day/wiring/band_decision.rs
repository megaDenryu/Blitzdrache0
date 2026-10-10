//! 起動指定が抑止しなければ世界級の遠景があるとき距離区分の割り当てを差し替え、その結果を検収へ報告する。

use super::天空配線;
use blitz_appearance::世界級の遠景の有無;

impl 天空配線 {
    pub(in crate::app) fn 距離区分の分け方を確定する(&mut self, 世界級の遠景がある: bool) {
        if !self.明示境界を使わないか {
            self.天空の見え方.set世界級の遠景があるとき距離区分の割り当て(世界級の遠景の有無::new(世界級の遠景がある));
        }
        crate::reports::shadow_band_assignment::影の距離区分の分け方を表示する(self.天空の見え方.基準ライティング().多段設定().割り当て(), 世界級の遠景がある, self.明示境界を使わないか);
    }
}
