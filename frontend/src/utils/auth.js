const TOKEN_KEY = 'crate.admin.token'

export function getAdminToken() {
  try {
    return localStorage.getItem(TOKEN_KEY) || ''
  } catch {
    return ''
  }
}

export function setAdminToken(token) {
  try {
    localStorage.setItem(TOKEN_KEY, token || '')
  } catch {
    /* storage can be unavailable in private mode — session still works via memory */
  }
}

export function clearAdminToken() {
  try {
    localStorage.removeItem(TOKEN_KEY)
  } catch {
    /* noop */
  }
}
