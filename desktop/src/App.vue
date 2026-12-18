<script setup lang="ts">
import { ref, onMounted } from "vue";
import { getProtocolVersion } from "./services/protocol";

const protocolVersion = ref<number | null>(null);

onMounted(async () => {
  protocolVersion.value = await getProtocolVersion();
});
</script>

<template>
  <main class="container">
    <h1>OpenSmartDeck</h1>
    <p>Protocol version: {{ protocolVersion ?? "loading..." }}</p>
  </main>
</template>

<style scoped>
.container {
  font-family: sans-serif;
  background: #121212;
  color: #e0e0e0;
  min-height: 100vh;
  padding: 2rem;
}
</style>
