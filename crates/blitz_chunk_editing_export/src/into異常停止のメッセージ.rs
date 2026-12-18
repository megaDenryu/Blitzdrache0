//! @explain into異常停止のメッセージ: 異常停止を捕まえたときの運び物から、本文の文字列を取り出す。

use std::any::Any;

const 文字列でない本文の代わりの文: &str = "本文が文字列でない異常停止だった";

/// @explain 運び物が `&str` か `String` なら本文を返し、ほかなら決まった文を返す。
pub(crate) fn into異常停止のメッセージ(原因: Box<dyn Any + Send>) -> String {
    if let Some(本文) = 原因.downcast_ref::<&str>() {
        return (*本文).to_string();
    }
    if let Some(本文) = 原因.downcast_ref::<String>() {
        return 本文.clone();
    }
    文字列でない本文の代わりの文.to_string()
}
