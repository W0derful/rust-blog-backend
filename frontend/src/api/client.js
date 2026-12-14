const API_BASE = (import.meta.env.VITE_API_BASE || '').replace(/\/$/, '')

export class ApiError extends Error {
  constructor(message, status = 0, code = 'ERROR') {
    super(message)
    this.name = 'ApiError'
    this.status = status
    this.code = code
  }
}

export function toQuery(params = {}) {
  const search = new URLSearchParams()
  for (const [key, value] of Object.entries(params)) {
    if (value === undefined || value === null || value === '') continue
    search.set(key, String(value))
  }
  const query = search.toString()
  return query ? `?${query}` : ''
}

async function request(path, options = {}) {
  const { method = 'GET', body, token, signal, headers = {} } = options
  const finalHeaders = { Accept: 'application/json', ...headers }
  if (body !== undefined) finalHeaders['Content-Type'] = 'application/json'
  if (token) finalHeaders['X-Admin-Token'] = token

  let response
  try {
    response = await fetch(`${API_BASE}${path}`, {
      method,
      headers: finalHeaders,
      body: body !== undefined ? JSON.stringify(body) : undefined,
      signal,
    })
  } catch (error) {
    if (error?.name === 'AbortError') throw error
    throw new ApiError(
      '无法连接后端服务，请确认 Rust 后端已在 127.0.0.1:3000 启动。',
      0,
      'NETWORK_ERROR',
    )
  }

  if (response.status === 204) return null

  const text = await response.text()
  let data = null
  if (text) {
    try {
      data = JSON.parse(text)
    } catch {
      data = text
    }
  }

  if (!response.ok) {
    const message =
      (data && typeof data === 'object' && (data.message || data.error)) ||
      (typeof data === 'string' && data) ||
      `请求失败（HTTP ${response.status}）`
    throw new ApiError(message, response.status, data?.code || 'HTTP_ERROR')
  }

  return data
}

export const api = {
  // ---- public ----
  health: () => request('/api/health'),
  listPosts: (params = {}) => request(`/api/posts${toQuery(params)}`),
  getPost: (id) => request(`/api/posts/${encodeURIComponent(id)}`),
  getPostBySlug: (slug) => request(`/api/posts/slug/${encodeURIComponent(slug)}`),
  listComments: (postId) => request(`/api/posts/${encodeURIComponent(postId)}/comments`),
  createComment: (postId, payload) =>
    request(`/api/posts/${encodeURIComponent(postId)}/comments`, {
      method: 'POST',
      body: payload,
    }),
  listTags: () => request('/api/tags'),

  // ---- public write endpoints (the backend keeps these open; the admin UI
  // sends its token too, so both local and protected deployments work) ----
  createPost: (payload, token) =>
    request('/api/posts', { method: 'POST', body: payload, token }),
  updatePost: (id, payload, token) =>
    request(`/api/posts/${encodeURIComponent(id)}`, {
      method: 'PUT',
      body: payload,
      token,
    }),
  deletePost: (id, token) =>
    request(`/api/posts/${encodeURIComponent(id)}`, { method: 'DELETE', token }),
  deleteComment: (id, token) =>
    request(`/api/comments/${encodeURIComponent(id)}`, { method: 'DELETE', token }),

  // ---- admin ----
  adminLogin: (username, password) =>
    request('/api/admin/login', {
      method: 'POST',
      body: { username, password },
    }),
  adminStats: (token, signal) => request('/api/admin/stats', { token, signal }),
  adminPosts: (params, token, signal) =>
    request(`/api/admin/posts${toQuery(params)}`, { token, signal }),
  adminComments: (params, token, signal) =>
    request(`/api/admin/comments${toQuery(params)}`, { token, signal }),
  adminTags: (token, signal) => request('/api/admin/tags', { token, signal }),
  createTag: (name, token) =>
    request('/api/admin/tags', { method: 'POST', body: { name }, token }),
  renameTag: (id, name, token) =>
    request(`/api/admin/tags/${encodeURIComponent(id)}`, {
      method: 'PUT',
      body: { name },
      token,
    }),
  deleteTag: (id, token) =>
    request(`/api/admin/tags/${encodeURIComponent(id)}`, { method: 'DELETE', token }),
  batchDeletePosts: (ids, token) =>
    request('/api/admin/posts/batch-delete', { method: 'POST', body: { ids }, token }),
  batchStatusPosts: (ids, status, token) =>
    request('/api/admin/posts/batch-status', {
      method: 'POST',
      body: { ids, status },
      token,
    }),
}
