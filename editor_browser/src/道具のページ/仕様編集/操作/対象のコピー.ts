import type { 仕様バリアント素データ, 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from './バリアントの位置.ts'

// バリアントの見分けとは、バリアント1つを同じシートの別のバリアントと見分けるための値(タグとカラムのキーの並び)のことである。
// 足したバリアントは同じ既定のカラムを持つため、同じ位置の要素の素データだけでは、別のバリアントの同じ位置の要素と区別できない。
interface バリアントの見分け {
    readonly タグ: string
    readonly カラムのキーの並び: readonly string[]
}

function 見分けを作る(バリアント: 仕様バリアント素データ): バリアントの見分け {
    return { タグ: バリアント.tag, カラムのキーの並び: バリアント.columns.map((カラム) => カラム.key) }
}

export function バリアントを探す(ファイル: 仕様データの素データ, 位置: バリアントの位置): 仕様バリアント素データ | undefined {
    return ファイル.find((シート) => シート.id === 位置.シート識別子)?.variants[位置.バリアント位置]
}

// 対象のコピーとは、位置で指す対象を、後で同じものかを確かめるために取る値のことである。対象が無ければ undefined を返す。
// 要素のコピーは、バリアントの見分けと対象の要素だけを持つ(バリアント全体を入れると、相手が同じバリアントの別の要素を変えるたびに食い違うため)。
export function バリアントのコピーを取る(ファイル: 仕様データの素データ, 位置: バリアントの位置): unknown {
    const バリアント = バリアントを探す(ファイル, 位置)
    return バリアント === undefined ? undefined : { 見分け: 見分けを作る(バリアント) }
}

export function カラムのコピーを取る(ファイル: 仕様データの素データ, 位置: バリアントの位置, カラム位置: number): unknown {
    const バリアント = バリアントを探す(ファイル, 位置)
    const カラム = バリアント?.columns[カラム位置]
    return バリアント === undefined || カラム === undefined ? undefined : { 見分け: 見分けを作る(バリアント), 対象: カラム }
}

export function 行のコピーを取る(ファイル: 仕様データの素データ, 位置: バリアントの位置, 行位置: number): unknown {
    const バリアント = バリアントを探す(ファイル, 位置)
    const 行 = バリアント?.rows[行位置]
    return バリアント === undefined || 行 === undefined ? undefined : { 見分け: 見分けを作る(バリアント), 対象: 行 }
}

export function 値オブジェクトのコピーを取る(ファイル: 仕様データの素データ, シート識別子: string, 位置: number): unknown {
    return ファイル.find((シート) => シート.id === シート識別子)?.valueObjects[位置]
}
