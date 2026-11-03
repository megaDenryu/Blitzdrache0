//! 閉じられたときの扱いKind: 決まった回数を描き終える前にウィンドウが閉じられたことを、その起動が成功か失敗かの区別。

/// 閉じられたときの扱いKindとは、イベントループが終わったとき、利用者の手で閉じられていたことを、その起動が成功として終えるか失敗として終えるかの区別のことである。人が編集する起動と画面なしの起動は閉じられることが正常な終わりであり、決まった回数を描く起動は描き終える前に閉じられると何も判定していないため失敗である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 閉じられたときの扱いKind {
    成功,
    失敗,
}

impl 閉じられたときの扱いKind {
    /// 閉じられたときの終了コードを返す。失敗とするときは、何も判定できていないことをログへ出す。
    pub(crate) fn to閉じられたときの終了コード(self) -> std::process::ExitCode {
        match self {
            Self::成功 => std::process::ExitCode::SUCCESS,
            Self::失敗 => {
                log::error!("[blitz_editor] 決まった回数を描き終える前にウィンドウが閉じられたため、何も判定できていない");
                std::process::ExitCode::FAILURE
            }
        }
    }
}
