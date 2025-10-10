import { describe, it, expect } from 'vitest';
import { validateApiResponse } from './validateApiResponse';

describe('validateApiResponse', () => {
  it('should return error for null response', () => {
    const result = validateApiResponse(null);
    expect(result.error).toBeDefined();
  });

  it('should return error for non-object response', () => {
    const result = validateApiResponse('string');
    expect(result.error).toBeDefined();
  });

  it('should accept valid response with data', () => {
    const result = validateApiResponse({ data: { test: true } });
    expect(result.data).toBeDefined();
  });

  it('should accept valid response with error', () => {
    const result = validateApiResponse({ error: 'test error' });
    expect(result.error).toBeDefined();
  });

  it('should return error for invalid structure', () => {
    const result = validateApiResponse({ invalid: true });
    expect(result.error).toBeDefined();
  });
});
