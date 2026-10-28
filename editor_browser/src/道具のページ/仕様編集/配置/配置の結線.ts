import type { DivC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集のページの状態, 仕様編集の窓口, 購読の解除 } from '../ページの状態/index.ts'
import { シートが無い印 } from '../style.css.ts'
import { 選んでいるシートの追従 } from './選んでいるシートの追従.ts'

// 配置の結線とは、配置が生きている間だけ、ページの状態へ窓口を結び、状態の変化を購読し、映し直しを画面の部品へ配る係のことである。
// 配置を作るときに作り、片付けるときに片付ける。窓口は、配置が生きている間だけ結ぶ。
// 映し直しは、選んでいるシートの追従を先に行い、文書にシートが無いときは配置の根へ印を付ける。
export class 配置の結線 {
    private readonly 追従: 選んでいるシートの追従
    private readonly 購読の解除: 購読の解除

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        private readonly 窓口: 仕様編集の窓口,
        private readonly 根: DivC,
        private readonly 画面を映す: (文書: 仕様データの素データ) => void,
    ) {
        this.追従 = new 選んでいるシートの追従(状態)
        状態.窓口を結ぶ(窓口)
        this.購読の解除 = 状態.購読する(() => this.映し直す())
    }

    // シェルが映した文書を、ページの状態へ渡す。状態が購読者へ知らせるため、映し直しは購読の側で行う。
    映す(文書: 仕様データの素データ): void {
        this.状態.映す(文書)
    }

    // 片付けるとき、入力中の下書きを送る列へ積む。DOM から外した入力欄には blur も change も起きないことがあるためである。
    // 窓口を外した後に積むため、列は新しい配置が窓口を結んで映すまで止まり、映すと送り出す。
    片付ける(): void {
        this.購読の解除()
        this.状態.窓口を外す(this.窓口)
        this.状態.入力中の下書きを全部確定する()
    }

    private 映し直す(): void {
        if (this.追従.整える()) return
        const 文書 = this.状態.映した文書()
        if (文書 === undefined) return
        this.根.toggleAttribute(シートが無い印.attribute, 文書.length === 0, シートが無い印.value.無い)
        this.画面を映す(文書)
    }
}
