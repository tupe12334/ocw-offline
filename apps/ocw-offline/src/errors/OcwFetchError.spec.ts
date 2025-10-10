import { OcwFetchError } from './OcwFetchError';

describe('OcwFetchError', () => {
  it('should create an error with message', () => {
    const error = new OcwFetchError('Test error');
    expect(error.message).toBe('Test error');
    expect(error.name).toBe('OcwFetchError');
  });

  it('should create an error with cause', () => {
    const cause = new Error('Original error');
    const error = new OcwFetchError('Test error', cause);
    expect(error.cause).toBe(cause);
  });
});
