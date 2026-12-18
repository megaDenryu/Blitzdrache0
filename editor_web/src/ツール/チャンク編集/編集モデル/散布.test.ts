import { describe, it } from 'node:test'
import assert from 'node:assert/strict'
import { 散布 } from './散布.ts'

describe('散布編集モデル', () => {
    it('同一の乱数の種から常に完全に同一の散布結果が得られること', () => {
        const 設定 = { 最小間隔メートル: 8.0, 乱数の種: 1234567890123456789n }
        const 一辺 = 128

        const 結果1 = 散布.calc標本化(設定, 一辺)
        const 結果2 = 散布.calc標本化(設定, 一辺)

        assert.ok(結果1.length > 0, '散布結果が1点以上生成されるべき')
        assert.deepStrictEqual(結果1, 結果2, '同一の種から得られる散布結果は厳密に一致するべき')
    })

    it('異なる乱数の種からは異なる散布結果が得られること', () => {
        const 設定1 = { 最小間隔メートル: 8.0, 乱数の種: 100n }
        const 設定2 = { 最小間隔メートル: 8.0, 乱数の種: 200n }
        const 一辺 = 128

        const 結果1 = 散布.calc標本化(設定1, 一辺)
        const 結果2 = 散布.calc標本化(設定2, 一辺)

        assert.notDeepStrictEqual(結果1, 結果2, '異なる種からは異なる散布結果が得られるべき')
    })

    it('個体一覧の安定識別子がチャンクごとに分かれ、同じ設定からは同じ列になること', () => {
        const 設定 = { 最小間隔メートル: 8.0, 乱数の種: 555n }
        const 一辺 = 128

        const 原点 = 散布.個体一覧を確定する({ x: 0, z: 0 }, 設定, 一辺)
        const 原点をもう一度 = 散布.個体一覧を確定する({ x: 0, z: 0 }, 設定, 一辺)
        const 隣 = 散布.個体一覧を確定する({ x: -1, z: 2 }, 設定, 一辺)

        assert.ok(原点.length > 0, '個体が1件以上確定されるべき')
        assert.deepStrictEqual(原点, 原点をもう一度, '同じチャンクと同じ設定からは同じ個体一覧になるべき')
        assert.strictEqual(原点[0]?.安定識別子, '散布-x0z0-0')
        assert.strictEqual(隣[0]?.安定識別子, '散布-x-1z2-0')
        assert.strictEqual(new Set(原点.map((個体) => 個体.安定識別子)).size, 原点.length, '安定識別子が重複しないべき')
    })
})
