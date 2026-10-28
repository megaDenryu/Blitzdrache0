import { DivC, span } from 'sengen-ui'
import { 押せるボタン } from '../../../../シェル/道具のページの契約/index.ts'
import type { 本文の操作係 } from '../本文の操作係.ts'
import { 場面区切りの札のクラス, 場面区切りの行のクラス } from './style.css.ts'

// 場面区切りのブロックとは、場面区切りのブロック1つを、区切りの表示と消すボタンで組んだ部品のことである。文を持たないため、入力欄は無い。
export class 場面区切りのブロック extends DivC {
    constructor(ブロック: string, 操作: 本文の操作係) {
        super({ class: 場面区切りの行のクラス })
        this.childs([span({ class: 場面区切りの札のクラス, text: '場面区切り' }), new 押せるボタン('消す').onClick(() => 操作.場面区切りを消す(ブロック))])
    }
}
