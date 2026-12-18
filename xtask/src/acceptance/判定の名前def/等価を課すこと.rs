//! @explain @purpose 判定の名前が課す、値が等しいことの比べ。触れるのは名前だけである。
//!
//! 数と文字列で口を分けるのは、文字列が大小を持たず写しの計算コストも違うためである。数は写しの計算コストが無いため値で受け、
//! 文字列は借りて受けて破れになるときだけ写す。数直線上の位置の比べは`順序を課すこと`が持つ。

use super::判定の名前;
use crate::acceptance::error::{判定Error, 判定ErrorKind};
use crate::acceptance::判定が比べる値def::{判定が比べる値, 判定で比べられる値};

impl 判定の名前 {
    pub fn check一致<値: 判定で比べられる値>(&self, 実測: 値, 期待: 値) -> Result<(), 判定Error> {
        if 実測 == 期待 {
            return Ok(());
        }
        Err(self.破れを組む(判定ErrorKind::一致するはずが食い違った {
            実測: 実測.判定が比べる値へ写す(),
            期待: 期待.判定が比べる値へ写す(),
        }))
    }

    /// @explain 実測の文字列が期待の文字列と等しいことを課す。行の文言や段の表示のように大小を持たない値がこの口を通る。
    pub fn check文字列の一致(&self, 実測: &str, 期待: &str) -> Result<(), 判定Error> {
        if 実測 == 期待 {
            return Ok(());
        }
        Err(self.破れを組む(判定ErrorKind::一致するはずが食い違った {
            実測: 判定が比べる値::文字列(実測.to_string()),
            期待: 判定が比べる値::文字列(期待.to_string()),
        }))
    }

    pub fn check真であること(&self, 実測: bool) -> Result<(), 判定Error> {
        if 実測 {
            return Ok(());
        }
        self.check文字列の一致("偽", "真")
    }

    pub fn check零件であること<値: 判定で比べられる値>(&self, 件数: 値) -> Result<(), 判定Error> {
        if 件数 == 値::零 {
            return Ok(());
        }
        Err(self.破れを組む(判定ErrorKind::零件のはずが残った {
            件数: 件数.判定が比べる値へ写す()
        }))
    }
}
