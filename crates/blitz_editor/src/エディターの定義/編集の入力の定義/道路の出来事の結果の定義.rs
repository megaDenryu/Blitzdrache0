//! 道路の出来事の結果: 道作成と道編集のモードの出来事を1つ受けた結果、絵が変わらないか、絵だけが変わるか、道路のコマンドを開いているファイルへ適用して範囲を変えたかの区別。
//! ファイルを変えた後に絵と題名を揃えるのはエディターであるため、適用した範囲をこの値で返し、編集の出来事の受け取りはエディターの揃えを呼ばない。選択と建物のモードの左ボタンの出来事の結果も、同じ区別で返す。

use blitz_chunk_editing_core::チャンク編集の変更の範囲;
use blitz_design::{MResult, MValueObject, M不変Data};

/// 道路の出来事の結果とは、出来事が絵を変えないか、絵を変えたか(点をつかんだ・動かした・中止した・選択を変えた・知らせを出した)、道路のコマンドを適用してファイルの範囲を変えたかの区別のことである。
#[derive(Debug, Clone, PartialEq)]
pub(in super::super) enum 道路の出来事Result {
    絵は変わらない,
    絵が変わる,
    ファイルの範囲を変えた(チャンク編集の変更の範囲),
}

impl M不変Data for 道路の出来事Result {}
impl MValueObject for 道路の出来事Result {}
impl MResult for 道路の出来事Result {}
