//! パネルの層で行った操作の結果: パネルの集まりが、画面から求めた操作を1つ受けて、自分で行ったか、エディターが振り分けるかを返す値。
//! 行ったなら、エディターが続けて行うことは無い。
//! 参照: `_doc/設計/エディターの部品の型の実装の設計.md`。

use blitz_design::{MResult, MValueObject, M不変Data};

use super::エディターが振り分ける画面の操作;

/// パネルの層で行った操作の結果とは、パネルの層が操作を行ったか(パネルを開いた・並べ方を替えた・操作の一覧を出した・エディターを終了する印を付けた・道具へ操作を渡した)、パネルの層の操作でなくエディターが振り分けるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum パネルの層で行った操作Result {
    パネルの層で行った,
    エディターが振り分ける操作が残った(エディターが振り分ける画面の操作),
}

impl M不変Data for パネルの層で行った操作Result {}
impl MValueObject for パネルの層で行った操作Result {}
impl MResult for パネルの層で行った操作Result {}
