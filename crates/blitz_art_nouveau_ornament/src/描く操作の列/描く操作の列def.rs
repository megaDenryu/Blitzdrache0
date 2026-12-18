//! @explain @external 描く操作の列(Canvas の `ctx` の代わりに書く先)。

use super::{作りかけの経路, 凸の切り抜き, 拡大の倍率, 描く操作, 描く状態, 楕円の弧, 経路の切り抜きError, 経路の区間, 線の端, 線の継ぎ目};
use crate::幾何::{ずれ, 楕円の半径, 点, 角};
use crate::色::{リトグラフの色, 塗りの色};

/// @proof @explain @contract @external @purpose 描く操作の列とは、器官の絵・茎の絵・飾りの見た目が、Canvas の `ctx` の代わりに書く先のことである(名前は裁定待ちの語)。これから描く塗る操作と線を引く操作を、書いた順に積む。
/// メソッドは Canvas の関数と1対1に対応し、JS の呼び出しと同じ順・同じ値で書けば、同じ絵の操作が積まれる。対応はメソッドごとの説明にある。
/// Canvas と同じく、経路の点は足した時点の変換の行列で写して持ち、塗る操作と線を引く操作はその時点の行列・塗りの色・線の形・不透明度・切り抜きを持つ。
/// 空の列は `Default` で作り、変換の行列は単位行列から始まる。書くたびに書き換えるので、設計解釈マーカーを付けない。
#[derive(Debug, Default)]
pub struct 描く操作の列 {
    経路: 作りかけの経路,
    今の状態: 描く状態,
    積んだ状態list: Vec<描く状態>, // Canvas の `save()` で積んだ状態
    操作list: Vec<描く操作>,
}

impl 描く操作の列 {
    /// @explain 書いた順の描く操作。
    pub fn 操作list(&self) -> &[描く操作] {
        &self.操作list
    }

    /// @explain 列を使い切って、書いた順の描く操作を渡す。
    pub fn into操作list(self) -> Vec<描く操作> {
        self.操作list
    }

    /// @explain @external 今の描く状態を積む。Canvas の `save()`。
    pub fn 状態を積む(&mut self) {
        self.積んだ状態list.push(self.今の状態.clone());
    }

    /// @explain @external @contract @purpose 最後に積んだ描く状態へ戻す。Canvas の `restore()`。Canvas と同じく、積んだ状態が無ければ何もしない。
    /// 注意: JS で釣り合っていた `save` と `restore` が移植で崩れたことに気づけるよう、開発のビルドでは止める。
    pub fn 状態を戻す(&mut self) {
        debug_assert!(!self.積んだ状態list.is_empty(), "積んだ状態が無いのに状態を戻そうとした");
        if let Some(積んだ状態) = self.積んだ状態list.pop() {
            self.今の状態 = 積んだ状態;
        }
    }

    /// @explain @external 変換の行列の内側に平行移動を掛ける。Canvas の `translate(x, y)`。
    pub fn 平行移動する(&mut self, ずれ: ずれ) {
        self.今の状態.平行移動する(ずれ);
    }

    /// @explain @external 変換の行列の内側に回転を掛ける。Canvas の `rotate(角)`。
    pub fn 回転する(&mut self, 角: 角) {
        self.今の状態.回転する(角);
    }

    /// @explain @external 変換の行列の内側に拡大を掛ける。Canvas の `scale(横, 縦)`。
    pub fn 拡大する(&mut self, 倍率: 拡大の倍率) {
        self.今の状態.拡大する(倍率);
    }

    /// @explain @external 塗る操作に使う塗りの色を決める。Canvas の `fillStyle = …`。
    pub fn set塗りの色(&mut self, 塗りの色: impl Into<塗りの色>) {
        self.今の状態.set塗りの色(塗りの色.into());
    }

    /// @explain @external 線を引く操作に使う線の色を決める。Canvas の `strokeStyle = …`。
    pub fn set線の色(&mut self, 線の色: impl Into<塗りの色>) {
        self.今の状態.set線の色(線の色.into());
    }

    /// @explain @external @contract 局所の座標の線の太さを決める。Canvas の `lineWidth = …`。Canvas と同じく、0以下か有限でない太さは無視する。
    pub fn set線の太さ(&mut self, 太さ: f64) {
        self.今の状態.set線の太さ(太さ);
    }

    /// @explain @external 線の端の形を決める。Canvas の `lineCap = …`。
    pub fn set線の端(&mut self, 端: 線の端) {
        self.今の状態.set線の端(端);
    }

    /// @explain @external 線の継ぎ目の形を決める。Canvas の `lineJoin = …`。
    pub fn set線の継ぎ目(&mut self, 継ぎ目: 線の継ぎ目) {
        self.今の状態.set線の継ぎ目(継ぎ目);
    }

    /// @explain @external 今の不透明度。Canvas の `globalAlpha` を読むこと(`globalAlpha *= 濃さ` の右辺)に当たる。
    pub fn 不透明度(&self) -> f64 {
        self.今の状態.不透明度()
    }

    /// @explain @external @contract 不透明度を決める。Canvas の `globalAlpha = …`。Canvas と同じく、0〜1の外か非数は無視する。
    pub fn set不透明度(&mut self, 不透明度: f64) {
        self.今の状態.set不透明度(不透明度);
    }

    /// @explain @external 経路を空にする。Canvas の `beginPath()`。
    pub fn 経路を空にする(&mut self) {
        self.経路.空にする();
    }

    /// @explain @external 点から新しい部分経路を始める。Canvas の `moveTo(x, y)`。
    pub fn 部分経路を始める(&mut self, 点: 点) {
        self.経路.部分経路を始める(self.今の状態.行列().calc写した点(点));
    }

    /// @explain @external 今の点から終点へ直線を足す。Canvas の `lineTo(x, y)`。
    pub fn 直線を足す(&mut self, 終点: 点) {
        self.経路.直線を足す(self.今の状態.行列().calc写した点(終点));
    }

    /// @explain @external 今の点から終点へ二次曲線を足す。Canvas の `quadraticCurveTo(cpx, cpy, x, y)`。
    pub fn 二次曲線を足す(&mut self, 制御点: 点, 終点: 点) {
        let 行列 = self.今の状態.行列();
        let 制御点 = 行列.calc写した点(制御点);
        self.経路.曲線を足す(
            制御点,
            経路の区間::二次曲線 {
                制御点, 終点: 行列.calc写した点(終点)
            },
        );
    }

    /// @explain @external 今の点から終点へ三次曲線を足す。Canvas の `bezierCurveTo(cp1x, cp1y, cp2x, cp2y, x, y)`。
    pub fn 三次曲線を足す(&mut self, 制御点1: 点, 制御点2: 点, 終点: 点) {
        let 行列 = self.今の状態.行列();
        let 制御点1 = 行列.calc写した点(制御点1);
        self.経路.曲線を足す(
            制御点1,
            経路の区間::三次曲線 {
                制御点1,
                制御点2: 行列.calc写した点(制御点2),
                終点: 行列.calc写した点(終点),
            },
        );
    }

    /// @explain @external 円の弧を足す。Canvas の `arc(x, y, 半径, 始めの角, 終わりの角)`(時計回り)。今の点から弧の始点への直線も足す。
    pub fn 弧を足す(&mut self, 中心: 点, 半径: f64, 始めの角: 角, 終わりの角: 角) {
        self.楕円の弧を足す(中心, 楕円の半径::from円の半径(半径), 角::fromラジアン(0.0), 始めの角, 終わりの角);
    }

    /// @explain @external 楕円の弧を足す。Canvas の `ellipse(x, y, 横の半径, 縦の半径, 回転, 始めの角, 終わりの角)`(時計回り)。今の点から弧の始点への直線も足す。
    pub fn 楕円の弧を足す(&mut self, 中心: 点, 半径: 楕円の半径, 回転: 角, 始めの角: 角, 終わりの角: 角) {
        self.経路.楕円の弧を足す(楕円の弧::from中心と半径と角(self.今の状態.行列(), 中心, 半径, 回転, 始めの角, 終わりの角));
    }

    /// @explain @external 今の部分経路を閉じる。Canvas の `closePath()`。
    pub fn 経路を閉じる(&mut self) {
        self.経路.閉じる();
    }

    /// @explain @external @contract 今の経路を塗りの色で塗る。Canvas の `fill()`(nonzero)。空の経路は何も積まない。
    pub fn 塗る(&mut self) {
        let 経路 = self.経路.固めた経路を取り出す();
        if !経路.空か() {
            self.操作list.push(描く操作::塗る(self.今の状態.to塗る操作(経路)));
        }
    }

    /// @explain @external @contract 今の経路に沿って線の色で線を引く。Canvas の `stroke()`。空の経路は何も積まない。
    pub fn 線を引く(&mut self) {
        let 経路 = self.経路.固めた経路を取り出す();
        if !経路.空か() {
            self.操作list.push(描く操作::線を引く(self.今の状態.to線を引く操作(経路)));
        }
    }

    /// @explain @external @contract @see 今の経路の内側だけに、この後の操作を限る。Canvas の `clip()`。`状態を戻す` で外れる。
    /// 経路が凸の形でなければ切り抜かずにエラーを返す(判断8)。
    pub fn try_切り抜く(&mut self) -> Result<(), 経路の切り抜きError> {
        let 切り抜き = 凸の切り抜き::try_from経路(&self.経路.固めた経路を取り出す())?;
        self.今の状態.切り抜きを足す(切り抜き);
        Ok(())
    }

    /// @explain @external @contract 今の経路を塗りの色で塗り、インクの線で縁取る。モックの `植物/インクの縁取り.js` の `現在の経路を塗って縁取る(ctx, 塗り, 線の太さ)` に当たり、線の色と太さは後の操作にも残る(JS と同じ)。
    pub fn 今の経路を塗ってインクで縁取る(&mut self, 塗りの色: impl Into<塗りの色>, 線の太さ: f64) {
        self.set塗りの色(塗りの色);
        self.塗る();
        self.set線の色(リトグラフの色::インク);
        self.set線の太さ(線の太さ);
        self.線を引く();
    }
}
