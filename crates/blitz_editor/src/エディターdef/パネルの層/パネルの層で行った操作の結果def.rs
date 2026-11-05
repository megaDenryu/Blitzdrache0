//! パネルの層で行った操作の結果: パネルの集まりが、画面から求めた操作を1つ受けて、自分で行ったか、エディターが振り分けるかを返す値。
//! パネルの層は再描画の予定を知らないため、絵を変えたかを値で返し、エディターが予定へ渡す。
//! 参照: `_doc/設計/エディターの部品の型の実装の設計.md`。

use blitz_design::{MResult, MValueObject, M不変Data};

use super::エディターが振り分ける画面の操作;

/// パネルの層で行った操作の結果とは、パネルの層が操作を行って絵が変わらないか、絵が変わるか(パネルを開いた・並べ方を替えた・操作の一覧を出した)、パネルの層の操作でなくエディターが振り分けるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum パネルの層で行った操作Result {
    絵は変わらない,
    絵が変わる,
    エディターが振り分ける(エディターが振り分ける画面の操作),
}

impl M不変Data for パネルの層で行った操作Result {}
impl MValueObject for パネルの層で行った操作Result {}
impl MResult for パネルの層で行った操作Result {}
