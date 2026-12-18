// @proof @explain @purpose 三次の正方行列: 変換の線形の部分を、列(x・y・z の軸の像)で持つ行列。極分解で回転の部分を取り出すためだけに使う、近似したローカル変換の中の計算の値である。
// 列は、変換で原点と3つの軸の先の点を写した位置の差から作る。`blitz_math` の変換の行列の中身を読まずに済ませるためである。

use blitz_math::{メートル, ローカル, 位置, 変換};

// @contract @purpose 極分解の繰り返しの上限と、止める差。回転と大きさの比が1万倍ほどまでの行列は、20回ほどで単精度の丸めの幅に収まる。
const 繰り返しの上限: usize = 64;
const 止める差: f32 = 1.0e-7;
// @contract @purpose 行列式を3つの列の長さの積で割った比(1を超えない)がこれ以下なら、線形の部分が退化しているとみなす。絶対値で決めると、3軸とも小さい正当な大きさ(0.0001倍など)を退化と取り違えるためである。
const 退化したとみなす比: f32 = 1.0e-6;
// @contract @purpose 長さを1にする列の長さの下限。回転の列(長さはほぼ1)にだけ使う。
const 長さを1にできる長さの下限: f32 = 1.0e-6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 三成分([f32; 3]);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 三次の正方行列 {
    列list: [三成分; 3],
}

impl 三成分 {
    pub(super) fn calc内積(&self, 相手: 三成分) -> f32 {
        self.0.iter().zip(相手.0).map(|(a, b)| a * b).sum()
    }

    pub(super) fn calc長さ(&self) -> f32 {
        self.calc内積(*self).sqrt()
    }

    // @explain 長さを1にした成分。長さが0に近ければ None を返す。
    pub(super) fn calc長さを1にした成分(&self) -> Option<[f32; 3]> {
        let 長さ = self.calc長さ();
        (長さ > 長さを1にできる長さの下限).then(|| self.0.map(|成分| 成分 / 長さ))
    }

    fn calc外積(&self, 相手: 三成分) -> 三成分 {
        let [ax, ay, az] = self.0;
        let [bx, by, bz] = 相手.0;
        三成分([ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx])
    }

    fn calc倍(&self, 倍率: f32) -> 三成分 {
        三成分(self.0.map(|成分| 成分 * 倍率))
    }

    fn calc和(&self, 相手: 三成分) -> 三成分 {
        三成分([0, 1, 2].map(|軸| self.0[軸] + 相手.0[軸]))
    }

    fn calc成分ごとの差の最大(&self, 相手: 三成分) -> f32 {
        [0, 1, 2].map(|軸| (self.0[軸] - 相手.0[軸]).abs()).into_iter().fold(0.0, f32::max)
    }
}

impl 三次の正方行列 {
    // @explain 変換が原点を写した位置と、線形の部分の行列。
    pub(super) fn from変換の位置と線形の部分(変換: &変換<ローカル, ローカル>) -> (位置<ローカル>, Self) {
        let 原点 = 変換.適用する(位置::zero());
        let 原点の成分 = 成分(原点);
        let 軸の先 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|[x, y, z]| 成分(変換.適用する(位置::new(メートル::new(x), メートル::new(y), メートル::new(z)))));
        let 列list = 軸の先.map(|先| 先.calc和(原点の成分.calc倍(-1.0)));
        (原点, Self { 列list })
    }

    pub(super) fn 列(&self, 軸: usize) -> 三成分 {
        self.列list[軸]
    }

    // @explain 極分解の回転の部分。行列とその逆の転置の平均を繰り返し取る(ニュートン法)。行列式が正でなければ None を返す。
    pub(super) fn calc極分解の回転(&self) -> Option<Self> {
        let mut 回転 = *self;
        for _ in 0..繰り返しの上限 {
            let 逆の転置 = 回転.calc逆の転置()?;
            let 次 = Self {
                列list: [0, 1, 2].map(|軸| 回転.列list[軸].calc和(逆の転置.列list[軸]).calc倍(0.5)),
            };
            let 差 = [0, 1, 2].map(|軸| 次.列list[軸].calc成分ごとの差の最大(回転.列list[軸])).into_iter().fold(0.0, f32::max);
            回転 = 次;
            if 差 <= 止める差 {
                break;
            }
        }
        Some(回転)
    }

    // @explain @contract 回転の列に大きさを掛けた列が、この行列の列と許容差の中で一致するか。許容差は列の長さとの比である。
    pub(super) fn ずれが許容差以下か(&self, 回転: &Self, 大きさ: [f32; 3], 許容差の比: f32) -> bool {
        (0..3).all(|軸| {
            let 列 = self.列list[軸];
            回転.列list[軸].calc倍(大きさ[軸]).calc成分ごとの差の最大(列) <= 許容差の比 * 列.calc長さ()
        })
    }

    // @proof @explain 逆行列の転置。列 a・b・c の逆の転置の列は、b×c・c×a・a×b を行列式で割ったものである。行列式が、列の長さの積との比で正でなければ None を返す。
    fn calc逆の転置(&self) -> Option<Self> {
        let [a, b, c] = self.列list;
        let 行列式 = a.calc内積(b.calc外積(c));
        (行列式 > 退化したとみなす比 * a.calc長さ() * b.calc長さ() * c.calc長さ()).then(|| Self {
            列list: [b.calc外積(c), c.calc外積(a), a.calc外積(b)].map(|列| 列.calc倍(1.0 / 行列式)),
        })
    }
}

fn 成分(位置: 位置<ローカル>) -> 三成分 {
    三成分([位置.x().値(), 位置.y().値(), 位置.z().値()])
}
