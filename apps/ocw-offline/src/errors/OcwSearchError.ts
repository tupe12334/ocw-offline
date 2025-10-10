export class OcwSearchError extends Error {
  constructor(message: string, cause?: unknown) {
    super(message);
    this.name = 'OcwSearchError';
    this.cause = cause;
  }
}
