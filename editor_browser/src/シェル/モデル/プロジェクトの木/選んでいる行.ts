import type { プロジェクトの木 } from './プロジェクトの木.ts'
import { 場所 } from './場所.ts'
import type { 木の位置 } from './木の位置.ts'

export type 行の種類 = 'フォルダー' | 'ファイル'

// 選んでいる行とは、木で選んでいる行1つの、種類と位置のことである。フォルダーとファイルは、同じ位置を持てない。
export class 選んでいる行 {
    constructor(
        private readonly 行の種類: 行の種類,
        private readonly 位置: 木の位置,
    ) {}

    その行か(行の種類: 行の種類, 位置: 木の位置): boolean {
        return this.行の種類 === 行の種類 && this.位置.同じか(位置)
    }

    // 選んでいるフォルダーか、選んでいるファイルの親のフォルダーである。
    場所(): 場所 {
        switch (this.行の種類) {
            case 'フォルダー':
                return 場所.フォルダー(this.位置)
            case 'ファイル':
                return this.位置.親の場所
        }
    }

    // 取り直した木に、同じ種類の同じ位置の行がまだあるかを答える。消えた行を場所にして、無いフォルダーの下へ作らないためである。
    木に残っているか(木: プロジェクトの木): boolean {
        switch (this.行の種類) {
            case 'フォルダー':
                return 木.フォルダーを探す(this.位置) !== undefined
            case 'ファイル':
                return 木.ファイルを探す(this.位置) !== undefined
        }
    }
}
