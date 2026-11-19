import { DivC } from 'sengen-ui'
import { キー組み合わせを文字にする } from '../キー入力/キー組み合わせ.ts'
import { ショートカット操作の一覧 } from '../キー割り当て/ショートカット操作の一覧.ts'
import type { キー割り当て表, ショートカットの操作 } from '../ページの状態/index.ts'
import { キー割り当ての行 } from './キー割り当ての行.ts'
import { 行の並びのクラス } from './style.css.ts'

// キー割り当ての行の列とは、ショートカットの操作ごとのキー割り当ての行を、操作の一覧の順に縦へ並べた部品のことである。
// 操作の集まりは決まっているため、行は作ったときの1回だけ作り、映すときは文だけを替える。
export class キー割り当ての行の列 extends DivC {
    private readonly 行表 = new Map<ショートカットの操作, キー割り当ての行>()

    constructor(キー入力待ちを始める: (操作: ショートカットの操作) => void) {
        super({ class: 行の並びのクラス })
        for (const 説明 of ショートカット操作の一覧) {
            const 行 = new キー割り当ての行(説明.表示名, () => キー入力待ちを始める(説明.操作))
            this.行表.set(説明.操作, 行)
            this.child(行)
        }
    }

    映す(表: キー割り当て表, キー入力待ち中の操作: ショートカットの操作 | undefined): void {
        for (const [操作, 行] of this.行表) 行.映す(キー組み合わせを文字にする(表[操作]), 操作 === キー入力待ち中の操作)
    }
}
