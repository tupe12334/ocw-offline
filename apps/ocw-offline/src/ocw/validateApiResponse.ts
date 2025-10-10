import { ApiResponse } from './apiResponse';

export function validateApiResponse<T>(response: unknown): ApiResponse<T> {
  if (typeof response !== 'object' || response === null) {
    return { error: 'Invalid response type' };
  }

  const obj = response;
  if ('error' in obj || 'data' in obj) {
    return obj;
  }

  return { error: 'Invalid response structure' };
}
