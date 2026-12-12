import { call } from "./error";
import type { DataInfo } from "./generated";

export function dataInfo(): Promise<DataInfo> {
  return call<DataInfo>("data_info");
}
