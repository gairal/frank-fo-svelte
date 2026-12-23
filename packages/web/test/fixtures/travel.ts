import type { Travel } from "../../src/types.ts";

export const travelsFixture = (): Travel[] => [
  { coordinates: { latitude: 48.8566, longitude: 2.352_22 }, place: "Paris" },
  {
    coordinates: { latitude: 43.4832, longitude: -1.558_62 },
    place: "Biarritz",
  },
  {
    coordinates: { latitude: 43.3594, longitude: -1.766_13 },
    place: "Hendaye",
  },
  {
    coordinates: { latitude: 41.3879, longitude: 2.169_91 },
    place: "Barcelone",
  },
  { coordinates: { latitude: 47.5574, longitude: 7.592_59 }, place: "Bale" },
  {
    coordinates: { latitude: 52.3702, longitude: 4.895_17 },
    place: "Amsterdam",
  },
  { coordinates: { latitude: 39.7177, longitude: 21.6422 }, place: "Meteora" },
  {
    coordinates: { latitude: 64.1353, longitude: -21.8952 },
    place: "Reykjavik",
  },
  { coordinates: { latitude: 40.7144, longitude: -74.006 }, place: "New York" },
  {
    coordinates: { latitude: 38.8951, longitude: -77.0364 },
    place: "Washington",
  },
  { coordinates: { latitude: 25.789, longitude: -80.2264 }, place: "Miami" },
  {
    coordinates: { latitude: -22.9035, longitude: -43.2096 },
    place: "Rio de Janeiro",
  },
  { coordinates: { latitude: -25.6893, longitude: -54.433 }, place: "Igaçu" },
  {
    coordinates: { latitude: -12.9704, longitude: -38.5124 },
    place: "Salvador",
  },
  { coordinates: { latitude: -0.216_67, longitude: -78.5166 }, place: "Quito" },
  {
    coordinates: { latitude: 0.625_626, longitude: 90.3579 },
    place: "Galapagos",
  },
  { coordinates: { latitude: 28.6353, longitude: 77.225 }, place: "New Delhi" },
  {
    coordinates: { latitude: 27.036, longitude: 88.2627 },

    place: "Darjeeling",
  },
  { coordinates: { latitude: 22.5726, longitude: 88.3639 }, place: "Kolkata" },
  { coordinates: { latitude: 19.076, longitude: 72.8776 }, place: "Mumbai" },
  { coordinates: { latitude: 15.0424, longitude: 73.9876 }, place: "Goa" },
  {
    coordinates: { latitude: 12.9716, longitude: 77.5946 },
    place: "Bangalore",
  },
  { coordinates: { latitude: 8.7333, longitude: 76.7167 }, place: "Varkala" },
  { coordinates: { latitude: 16.8, longitude: 96.15 }, place: "Yangon" },
  { coordinates: { latitude: 21.3666, longitude: 95.4666 }, place: "Bagan" },
  {
    coordinates: { latitude: 20.5863, longitude: 96.9102 },
    place: "Inle Lake",
  },
  {
    coordinates: { latitude: 18.7897, longitude: 98.9845 },
    place: "Chiang Mai",
  },
  {
    coordinates: { latitude: 14.7125, longitude: 101.422 },
    place: "Pak Chong",
  },
  { coordinates: { latitude: 13.7522, longitude: 100.494 }, place: "Bangkok" },
  { coordinates: { latitude: 10.0956, longitude: 99.8404 }, place: "Koh Tao" },
  {
    coordinates: { latitude: 17.9628, longitude: 102.614 },
    place: "Vientiane",
  },
  {
    coordinates: { latitude: 19.8856, longitude: 102.135 },
    place: "Luang Prabang",
  },
  { coordinates: { latitude: 22.3364, longitude: 103.844 }, place: "Sa Pa" },
  { coordinates: { latitude: 21.0333, longitude: 105.85 }, place: "Ha Noi" },
  { coordinates: { latitude: 20.7921, longitude: 106.992 }, place: "Ha Long" },
  { coordinates: { latitude: 15.8801, longitude: 108.338 }, place: "Hoi An" },
  { coordinates: { latitude: 11.9404, longitude: 108.458 }, place: "Da Lat" },
  {
    coordinates: { latitude: 10.8231, longitude: 106.63 },
    place: "Ho Chi Minh City",
  },
  { coordinates: { latitude: 10.0318, longitude: 105.784 }, place: "Can Tho" },
  { coordinates: { latitude: 39.9042, longitude: 116.407 }, place: "Beijing" },
  { coordinates: { latitude: 31.2304, longitude: 121.474 }, place: "Shanghai" },
  { coordinates: { latitude: 29.6012, longitude: 103.485 }, place: "Emeishan" },
  { coordinates: { latitude: 24.7785, longitude: 110.497 }, place: "Yangshuo" },
  {
    coordinates: { latitude: 22.304, longitude: 114.165 },
    place: "Hong Kong",
  },
  { coordinates: { latitude: 25.0377, longitude: 102.722 }, place: "Kunming" },
  {
    coordinates: { latitude: 6.122, longitude: 102.252 },
    place: "Kota Bharu",
  },
  {
    coordinates: { latitude: 5.9178, longitude: 102.722 },
    place: "Pulau Perenthian",
  },
  {
    coordinates: { latitude: 2.784_92, longitude: 104.204 },
    place: "Pulau Tioman",
  },
  {
    coordinates: { latitude: 3.138_99, longitude: 101.687 },
    place: "Kuala Lumpur",
  },
  {
    coordinates: { latitude: 7.797_23, longitude: 110.369 },
    place: "Yogyakarta",
  },
  {
    coordinates: { latitude: 6.211_55, longitude: 106.845 },
    place: "Jakarta",
  },
  {
    coordinates: { latitude: 0.266_91, longitude: 100.383 },
    place: "Bukittinggi",
  },
  {
    coordinates: { latitude: 2.3235, longitude: 98.7281 },
    place: "Danau Toba",
  },
  {
    coordinates: { latitude: 5.880_18, longitude: 95.2533 },
    place: "Pulau Weh",
  },
  { coordinates: { latitude: 8.4974, longitude: 115.266 }, place: "Ubud" },
  { coordinates: { latitude: 8.241_98, longitude: 115.375 }, place: "Batur" },
  {
    coordinates: { latitude: 8.7278, longitude: 115.544 },
    place: "Nusa Penida",
  },
  {
    coordinates: {
      latitude: 37.770_443_352_285_4,
      longitude: 122.423_744_201_66,
    },
    place: "San Francisco",
  },
  {
    coordinates: {
      latitude: 39.091_699_613_104_6,
      longitude: 120.031_127_929_688,
    },
    place: "Tahoe",
  },
];
