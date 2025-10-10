export class OcwFetchError extends Error {
  constructor(message: string, cause?: unknown) {
    super(message);
    this.name = 'OcwFetchError';
    this.cause = cause;
  }
}
