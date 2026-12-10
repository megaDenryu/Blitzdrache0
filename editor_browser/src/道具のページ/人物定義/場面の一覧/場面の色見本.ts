import { SpanC } from 'sengen-ui'
import { 場面の色 } from '../進行の表/場面の色.ts'
import { 色見本のクラス } from './style.css.ts'

// 場面の色見本とは、場面の一覧の行に付ける、表のマスと同じ色の小さな四角のことである。表のマスと一覧の行を、色でも結び付ける。
export class 場面の色見本 extends SpanC {
    private 番号の今: number | undefined

    constructor() {
        super({ class: 色見本のクラス })
        this.setAttribute('aria-hidden', 'true')
    }

    色を置く(場面の番号: number): void {
        if (場面の番号 === this.番号の今) return
        this.番号の今 = 場面の番号
        this.setStyleCSS({ backgroundColor: 場面の色(場面の番号) })
    }
}
