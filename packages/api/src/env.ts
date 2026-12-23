import { config } from "dotenv";

type LogLevel = "debug" | "error" | "info";

config();

const { LOG_LEVEL: logLevel, PORT: port } = process.env;

export const LOG_LEVEL: LogLevel = (logLevel as LogLevel) || "error";
export const PORT = Number(port) || 8000;
