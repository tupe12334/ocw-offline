export class OcwGetCourseError extends Error {
  constructor(message: string, cause?: unknown) {
    super(message);
    this.name = 'OcwGetCourseError';
    this.cause = cause;
  }
}
