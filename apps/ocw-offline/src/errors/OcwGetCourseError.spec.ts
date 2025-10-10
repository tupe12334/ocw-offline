import { OcwGetCourseError } from './OcwGetCourseError';

describe('OcwGetCourseError', () => {
  it('should create an error with message', () => {
    const error = new OcwGetCourseError('Test error');
    expect(error.message).toBe('Test error');
    expect(error.name).toBe('OcwGetCourseError');
  });

  it('should create an error with cause', () => {
    const cause = new Error('Original error');
    const error = new OcwGetCourseError('Test error', cause);
    expect(error.cause).toBe(cause);
  });
});
