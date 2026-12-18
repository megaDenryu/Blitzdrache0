//! @see @explain @purpose 形の局所座標の位置を、形の種類に依らない求解の部品が扱える位置として見せるトレイト実装。
//!
//! 型自身の演算と別のファイルへ置くのは、こちらが外部トレイトの実装であり、型の定義とは変わる理由が別だからである。
//! 参照: `crates/blitz_collision/src/solver/求解が扱う位置def.rs`

use super::形の局所座標の位置def::形の局所座標の位置;
use super::形の局所座標の変位def::形の局所座標の変位;
use crate::solver::求解が扱う位置;

impl 求解が扱う位置 for 形の局所座標の位置 {
    type 変位 = 形の局所座標の変位;

    fn calc終点までの変位(&self, 終点: Self) -> 形の局所座標の変位 {
        形の局所座標の位置::calc終点までの変位(self, 終点)
    }
}
