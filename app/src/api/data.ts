import { call } from "./error";

/** The Data page of Settings (SPEC §9.7). */
export interface DataInfo {
  db_path: string;
  /** The database file plus its WAL file. */
  db_bytes: number;
  version: string;
}

export function dataInfo(): Promise<DataInfo> {
  return call<DataInfo>("data_info");
}
