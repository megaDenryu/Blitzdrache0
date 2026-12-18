//! @contract 組んだエディターの実行ファイル: release のビルドが作り、在ることを確かめた実行ファイル。setup.exe の組み立ての材料になる。
//! 作る関数は在ることを確かめてから値を返すため、ビルドを飛ばした裸のパスでインストーラーを組めない。

use blitz_file::絶対ファイルパス;

use super::インストーラーの組み立てerror::インストーラーの組み立てError;

pub(super) struct 組んだエディターの実行ファイル(絶対ファイルパス);

impl 組んだエディターの実行ファイル {
    /// @contract release のビルドが成功した後に呼ぶ。実行ファイルが無ければ、ビルドが成功したのに成果物が無いことを型付きエラーで返す。
    pub(super) fn try_new(パス: 絶対ファイルパス) -> Result<Self, インストーラーの組み立てError> {
        if パス.在るか() {
            Ok(Self(パス))
        } else {
            Err(インストーラーの組み立てError::組んだ実行ファイルが無い { パス })
        }
    }

    /// @explain ISCC.exe へ渡すファイル。
    pub(super) fn パス(&self) -> &絶対ファイルパス {
        &self.0
    }
}
