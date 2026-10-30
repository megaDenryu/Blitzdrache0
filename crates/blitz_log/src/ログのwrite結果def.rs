use crate::ログの1件;

pub(crate) enum ログのwrite結果 {
    書けた,
    上限に達した(ログの1件),
    上限のため書かなかった,
}
