import { OcwApiError } from './OcwApiError';

describe('OcwApiError', () => {
  it('should create an error with message', () => {
    const error = new OcwApiError('Test error');
    expect(error.message).toBe('Test error');
    expect(error.name).toBe('OcwApiError');
  });

  it('should create an error with cause', () => {
    const cause = new Error('Original error');
    const error = new OcwApiError('Test error', cause);
    expect(error.cause).toBe(cause);
  });
});
