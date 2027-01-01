import type { CapacitorConfig } from '@capacitor/cli';

const config: CapacitorConfig = {
  appId: 'com.gymflow.member',
  appName: 'GymFlow',
  webDir: 'dist',
  backgroundColor: '#06121d',
  android: {
    allowMixedContent: false,
  },
};

export default config;
