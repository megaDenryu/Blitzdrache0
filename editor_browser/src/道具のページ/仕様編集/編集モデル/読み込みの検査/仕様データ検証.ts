import type {
    仕様カラム素データ,
    仕様シート素データ,
    仕様バリアント素データ,
    値オブジェクト基底型,
    値オブジェクト素データ,
} from '../../../../生成/仕様編集.ts'
import { オブジェクトか } from './オブジェクト判定.ts'

// 生成した型（生成/仕様編集.ts）どおりの形をしているかを、外部境界（取り込んだJSON）で確かめる。

export function 仕様データ一覧の形か(値: unknown): 値 is readonly 仕様シート素データ[] {
    return Array.isArray(値) && 値.every(仕様シート素データの形か)
}

export function 仕様シート素データの形か(値: unknown): 値 is 仕様シート素データ {
    return (
        オブジェクトか(値) &&
        typeof 値.id === 'string' &&
        typeof 値.name === 'string' &&
        typeof 値.unionName === 'string' &&
        typeof 値.description === 'string' &&
        Array.isArray(値.valueObjects) &&
        値.valueObjects.every(値オブジェクト素データの形か) &&
        Array.isArray(値.variants) &&
        値.variants.every(仕様バリアント素データの形か)
    )
}

function 値オブジェクト素データの形か(値: unknown): 値 is 値オブジェクト素データ {
    return (
        オブジェクトか(値) &&
        typeof 値.name === 'string' &&
        値オブジェクト基底型の形か(値.baseType) &&
        選択肢の形か(値.options)
    )
}

function 仕様バリアント素データの形か(値: unknown): 値 is 仕様バリアント素データ {
    return (
        オブジェクトか(値) &&
        typeof 値.tag === 'string' &&
        Array.isArray(値.columns) &&
        値.columns.every(仕様カラム素データの形か) &&
        Array.isArray(値.rows) &&
        値.rows.every(行の形か)
    )
}

function 仕様カラム素データの形か(値: unknown): 値 is 仕様カラム素データ {
    return (
        オブジェクトか(値) &&
        typeof 値.key === 'string' &&
        typeof 値.type === 'string' &&
        (値.prefix === undefined || 値.prefix === null || typeof 値.prefix === 'string') &&
        選択肢の形か(値.options)
    )
}

function 値オブジェクト基底型の形か(値: unknown): 値 is 値オブジェクト基底型 {
    return 値 === 'string' || 値 === 'number' || 値 === 'boolean' || 値 === 'enum'
}

function 選択肢の形か(値: unknown): 値 is readonly string[] | null | undefined {
    if (値 === undefined || 値 === null) return true
    return Array.isArray(値) && 値.every(項目 => typeof 項目 === 'string')
}

function 行の形か(値: unknown): 値 is Record<string, string> {
    return オブジェクトか(値) && Object.values(値).every(セル => typeof セル === 'string')
}
