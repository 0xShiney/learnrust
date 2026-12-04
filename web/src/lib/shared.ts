export const appName = 'LearnRust';
export const docsRoute = '/docs';

export const gitConfig = {
  user: '0xShiney',
  repo: 'learnrust',
  branch: 'main',
};

export const repoUrl = `https://github.com/${gitConfig.user}/${gitConfig.repo}`;

export function getPageImageUrl(page: { slugs: string[] }) {
  return {
    url: `/og/docs/${page.slugs.join('/') || 'index'}/image.webp`,
  };
}
