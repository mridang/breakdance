/** A base. @public */
export abstract class Base<T = string> { protected secret = 1; private hidden = 2; readonly id: string = 'x'; static create(): Base { throw 1; } abstract run(a: T): void; }
/** @deprecated use B */
export class Impl extends Base<number> implements Iterable<number> {
  constructor(public name: string, opt?: number, ...rest: string[]) { super(); }
  run(a: number): void {}
  over(a: string): string; over(a: number): number; over(a: any): any { return a; }
  get v(): number { return 1; } set v(x: number) {}
  [Symbol.iterator](): Iterator<number> { throw 1; }
}
export interface Opts<K extends string = 'a'> extends Record<string, unknown> { a?: number; readonly b: K; c(x: number): void; new (x: string): Opts; (y: number): string; [k: string]: unknown }
export type U = 'a' | 'b' | number; export type I = { a: 1 } & { b: 2 };
export type Cond<T> = T extends string ? 'S' : never;
export type Mapped<T> = { readonly [K in keyof T]?: T[K] };
export type Tpl = `x-${string}`; export type Tup = [a: string, b?: number, ...r: boolean[]];
export enum E { A = 1, B = 'b' } export const enum CE { X }
export const k = 5; export let inferred = { a: 1, b: [1, 2] };
export function f<T extends object = {}>(a: T, b = 3, c?: string): asserts a is T { }
export function ov(a: string): string; export function ov(a: number): number; export function ov(a: any) { return a; }
/** @internal */ export function hidden(): void {}
export namespace NS { export const z = 1; export function g() {} }
export interface Merge { a: 1 } export interface Merge { b: 2 }
export declare function inferRet(): Promise<Map<string, number[]>>;
export const arrow = (x: number) => ({ y: x });
export default class Def {}
