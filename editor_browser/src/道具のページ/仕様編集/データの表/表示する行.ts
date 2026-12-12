import type { 仕様バリアント素データ } from '../../../生成/仕様編集.ts'

type 行 = 仕様バリアント素データ['rows'][number]

// 表示順だけを計算し、編集・削除に使う位置は保存順のまま返す。
export function 表示する行(バリアント: 仕様バリアント素データ, 絞る列: string | undefined, 絞る値: string, 並べる列: string | undefined, 降順: boolean): number[] {
    const 行位置: number[] = []
    バリアント.rows.forEach((行, 位置) => {
        if (絞る列 === undefined || 列の値(行, 絞る列) === 絞る値) 行位置.push(位置)
    })
    if (並べる列 === undefined) return 行位置
    const 数値列か = バリアント.columns.find((列) => 列.key === 並べる列)?.type === 'number'
    return 行位置.sort((左, 右) => {
        const 順序 = 値を比べる(列の値(バリアント.rows[左], 並べる列), 列の値(バリアント.rows[右], 並べる列), 数値列か)
        return 降順 ? -順序 : 順序
    })
}

export function 値ごとの行数(バリアント: 仕様バリアント素データ, 行位置の列: readonly number[], 列: string): [string | undefined, number][] {
    const 件数 = new Map<string | undefined, number>()
    for (const 位置 of 行位置の列) {
        const 値 = 列の値(バリアント.rows[位置], 列)
        件数.set(値, (件数.get(値) ?? 0) + 1)
    }
    return [...件数].sort(([左], [右]) => 値を比べる(左, 右, false))
}

function 列の値(行: 行, 列: string): string | undefined {
    return Object.hasOwn(行, 列) ? 行[列] : undefined
}

function 値を比べる(左: string | undefined, 右: string | undefined, 数値列か: boolean): number {
    if (左 === undefined || 右 === undefined) return Number(左 !== undefined) - Number(右 !== undefined)
    if (数値列か) {
        const 左の数 = 有限の数値(左)
        const 右の数 = 有限の数値(右)
        if (左の数 !== undefined && 右の数 !== undefined) return 左の数 - 右の数
        if (左の数 !== undefined || 右の数 !== undefined) return Number(右の数 !== undefined) - Number(左の数 !== undefined)
    }
    return 左 < 右 ? -1 : Number(左 > 右)
}

function 有限の数値(値: string): number | undefined {
    const 数 = Number(値)
    const 十進数 = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/
    return Number.isFinite(数) && 十進数.exec(値)?.[0] === 値 ? 数 : undefined
}
