import type { 仕様シート素データ, 仕様データの素データ } from '../../../生成/仕様編集.ts'

// ファイルから、識別子に当たるシートを探す。無ければ undefined を返す。
export function シートを探す(ファイル: 仕様データの素データ, 識別子: string): 仕様シート素データ | undefined {
    return ファイル.find((シート) => シート.id === 識別子)
}
