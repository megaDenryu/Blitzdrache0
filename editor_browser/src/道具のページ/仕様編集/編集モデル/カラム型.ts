import { メディア種別か, type メディア種別 } from './メディア種別.ts'

// カラムの型は、組み込みの8種か、同じシートが定義する値オブジェクトの参照かのどちらかである。
// 通信の形（生成/仕様編集.ts の 仕様カラム素データ.type）ではどちらも1つの文字列だが、
// 編集モデルの中では判別共用体として区別を保つ。文字列比較を各所へ書き散らさないためである。

export type 組み込みカラム型 = メディア種別 | 'autoid' | 'enum' | 'string' | 'number' | 'boolean'

export type カラム型 =
    | { readonly 区分: '組み込み'; readonly 型: 組み込みカラム型 }
    | { readonly 区分: '値オブジェクト参照'; readonly 名前: string }

const 組み込みカラム型一覧: readonly 組み込みカラム型[] = [
    'autoid',
    'image',
    'audio',
    'video',
    'enum',
    'string',
    'number',
    'boolean',
]

export function 組み込み型(型: 組み込みカラム型): カラム型 {
    return { 区分: '組み込み', 型 }
}

export function 値オブジェクト参照(名前: string): カラム型 {
    return { 区分: '値オブジェクト参照', 名前 }
}

export function 組み込みカラム型か(値: string): 値 is 組み込みカラム型 {
    return 組み込みカラム型一覧.some(候補 => 候補 === 値)
}

// 直列化形の型名文字列からカラム型を組み立てる。組み込み名でなければ値オブジェクト参照とみなす。
export function カラム型を文字列から作る(型名: string): カラム型 {
    return 組み込みカラム型か(型名) ? 組み込み型(型名) : 値オブジェクト参照(型名)
}

// カラム型を直列化形の型名文字列へ戻す。`カラム型を文字列から作る`の逆である。
export function カラム型を文字列にする(型: カラム型): string {
    return 型.区分 === '組み込み' ? 型.型 : 型.名前
}

export function 組み込みのどれかか(型: カラム型, 対象: 組み込みカラム型): boolean {
    return 型.区分 === '組み込み' && 型.型 === 対象
}

export function カラム型のメディア種別(型: カラム型): メディア種別 | undefined {
    if (型.区分 !== '組み込み') return undefined
    return メディア種別か(型.型) ? 型.型 : undefined
}

export function 値オブジェクト名(型: カラム型): string | undefined {
    return 型.区分 === '値オブジェクト参照' ? 型.名前 : undefined
}
