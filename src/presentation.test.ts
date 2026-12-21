import {describe,expect,it} from "vitest";import {seconds,percent,shortReceipt} from "./presentation";
describe("presentation",()=>{it("bounds percentages",()=>expect(percent(1.5)).toBe("100%"));it("formats seconds",()=>expect(seconds(12.2)).toBe("12s"));it("shortens receipts",()=>expect(shortReceipt("1234567890abcdef")).toBe("1234567890ab"));});
