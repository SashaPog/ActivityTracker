import { call } from "./error";
import type { DataInfo } from "./generated";

export function dataInfo(): Promise<DataInfo> {
  return call("data_info");
}
