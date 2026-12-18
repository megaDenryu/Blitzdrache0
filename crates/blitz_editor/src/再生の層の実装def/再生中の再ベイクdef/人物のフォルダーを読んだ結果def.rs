//! @explain @purpose @contract 人物のフォルダーを読んだ結果: 人物のフォルダーを1回読んだ結果(読めたフォルダーか、読めなかった理由)。
//! 見張りが、続けて2回読んだ結果を比べ、前回処理した結果と比べるために、読めなかった理由も含めて `==` で比べられる値にした。ファイルを変えずに読み直した結果は等しい(読んだ結果の順序が、ファイルシステムが返す順に依らず決まるため)。

use blitz_person_editing_core::{人物のフォルダー, 人物のフォルダーのreadError, 読んだ人物のフォルダー};

#[derive(Debug, Clone, PartialEq)]
pub(in crate::再生の層の実装def) struct 人物のフォルダーを読んだ結果(Result<読んだ人物のフォルダー, 人物のフォルダーのreadError>);

impl 人物のフォルダーを読んだ結果 {
    pub(super) fn read(フォルダー: &人物のフォルダー) -> Self {
        Self(フォルダー.try_read())
    }

    pub(super) fn 結果(&self) -> &Result<読んだ人物のフォルダー, 人物のフォルダーのreadError> {
        &self.0
    }
}
