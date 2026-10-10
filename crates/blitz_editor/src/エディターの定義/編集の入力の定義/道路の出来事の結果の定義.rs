//! 道路の出来事の結果: 筆と道路と建物の出来事を1つ受けた結果、絵が変わらないか、絵だけが変わるか、コマンドを開いているファイルへ適用してファイルを変えたかの区別。
//! ファイルを変えた後に絵と題名を揃えるのはエディターであるため、ファイルの変更の種類をこの値で返し、編集の出来事の受け取りはエディターの揃えを呼ばない。

use blitz_design::{MResult, MValueObject, M不変Data};

use super::super::ファイルの操作を行う流れ::ファイルの変更Kind;

/// 道路の出来事の結果とは、出来事が絵を変えないか、絵を変えたか(点をつかんだ・動かした・中止した・選択を変えた・知らせを出した)、コマンドを適用してファイルを変えたか(変えた種類を持つ)の区別のことである。
#[derive(Debug, Clone, PartialEq)]
pub(in super::super) enum 道路の出来事Result {
    絵は変わらない,
    絵が変わる,
    ファイルを変えた(ファイルの変更Kind),
}

impl M不変Data for 道路の出来事Result {}
impl MValueObject for 道路の出来事Result {}
impl MResult for 道路の出来事Result {}
