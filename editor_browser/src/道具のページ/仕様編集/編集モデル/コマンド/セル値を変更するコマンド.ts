import { バリアントを変える } from './バリアントの更新.ts'
import type { 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

export class セル値を変更するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
        readonly バリアント位置: number,
        readonly 行位置: number,
        readonly キー: string,
        readonly 新値: string,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return バリアントを変える(ファイル, this.シート識別子, this.バリアント位置, バリアント => バリアント.セル値を更新する(this.行位置, this.キー, this.新値))
    }
}
