import type { 仕様シート素データ } from '../../../生成/仕様編集.ts'
import { 型定義コードを生成する, type コード生成の言語, 仕様JSONを生成する } from '../編集モデル/コード生成/コード生成.ts'
import { 素データからシートを作る } from '../編集モデル/素データ変換.ts'
import type { プレビューの種類 } from '../ページの状態/index.ts'

// プレビューの本文を、シートの素データから作る。種類が JSON ならシートの JSON を、コード生成なら選んだ言語の型定義とクライアントコードを返す。
export function プレビューの本文を作る(シート: 仕様シート素データ | undefined, 種類: プレビューの種類, 言語: コード生成の言語): string {
    if (シート === undefined) return '// 仕様シートがありません'
    const 編集モデルのシート = 素データからシートを作る(シート)
    switch (種類) {
        case 'json':
            return 仕様JSONを生成する(編集モデルのシート)
        case 'コード生成':
            return 型定義コードを生成する(編集モデルのシート, 言語)
    }
}
