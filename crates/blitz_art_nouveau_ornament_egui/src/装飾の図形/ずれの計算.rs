//! ずれの計算。核のずれに、egui の図形を作るときだけ要る内積・外積・直角に回したずれを足す。

use blitz_art_nouveau_ornament::幾何::ずれ;

// ずれの計算とは、2つのずれの内積と外積、ずれを直角に回したずれのことである。
// 外積は z の成分であり、画面の座標(y が下向き)では、正なら相手が自分から時計回りの側にある。直角に回す向きも画面の座標で時計回り(Canvas の `rotate(π / 2)` と同じ向き)である。
pub(super) trait ずれの計算 {
    fn calc内積(&self, 相手: ずれ) -> f64;
    fn calc外積(&self, 相手: ずれ) -> f64;
    fn calc直角に回したずれ(&self) -> ずれ;
}

impl ずれの計算 for ずれ {
    fn calc内積(&self, 相手: ずれ) -> f64 {
        self.x() * 相手.x() + self.y() * 相手.y()
    }

    fn calc外積(&self, 相手: ずれ) -> f64 {
        self.x() * 相手.y() - self.y() * 相手.x()
    }

    fn calc直角に回したずれ(&self) -> ずれ {
        ずれ::new(-self.y(), self.x())
    }
}
