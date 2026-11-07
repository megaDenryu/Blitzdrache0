// 素データが等しいかとは、JSON の値として同じ中身かを、欄の並びの順と、値が undefined の欄(欄が無いのと同じ)を無視して比べることである。
// 当てた結果が最後に映したファイルと同じかの判定と、下書きの行のコピーと今の行の比較に使う。
export function 素データが等しいか(左: unknown, 右: unknown): boolean {
    if (左 === 右) return true
    if (Array.isArray(左) || Array.isArray(右)) {
        return Array.isArray(左) && Array.isArray(右) && 左.length === 右.length && 左.every((要素, 位置) => 素データが等しいか(要素, 右[位置]))
    }
    if (左 === null || 右 === null || typeof 左 !== 'object' || typeof 右 !== 'object') return false
    return 欄が等しいか(Object.entries(左), Object.entries(右))
}

function 欄が等しいか(左の欄List: readonly (readonly [string, unknown])[], 右の欄List: readonly (readonly [string, unknown])[]): boolean {
    const 左の有る欄 = 左の欄List.filter(([, 値]) => 値 !== undefined)
    const 右の有る欄 = new Map(右の欄List.filter(([, 値]) => 値 !== undefined))
    return 左の有る欄.length === 右の有る欄.size && 左の有る欄.every(([名前, 値]) => 右の有る欄.has(名前) && 素データが等しいか(値, 右の有る欄.get(名前)))
}
