export class OcwApiError extends Error {
  constructor(message: string, cause?: unknown) {
    super(message);
    this.name = 'OcwApiError';
    this.cause = cause;
  }
}
